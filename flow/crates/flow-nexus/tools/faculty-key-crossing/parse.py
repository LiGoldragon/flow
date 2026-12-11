"""Parse the generated Rust of ethos-zero: structs, tuple structs and enums."""
import re


class Type:
    """A Rust type expression: a path with generic arguments, or a tuple."""

    def __init__(self, text):
        self.text = text.strip()

    def __repr__(self):
        return self.text

    def split_generic(self):
        t = self.text
        m = re.match(r'^([\w:]+)<(.*)>$', t, re.S)
        if not m:
            return t, []
        head, inner = m.group(1), m.group(2)
        args, depth, cur = [], 0, ''
        for c in inner:
            if c == '<' or c == '(':
                depth += 1
            elif c == '>' or c == ')':
                depth -= 1
            if c == ',' and depth == 0:
                args.append(cur.strip())
                cur = ''
            else:
                cur += c
        if cur.strip():
            args.append(cur.strip())
        return head, [Type(a) for a in args]

    def container(self):
        head, args = self.split_generic()
        last = head.split('::')[-1]
        if last in ('Option', 'Vec', 'Box') and len(args) == 1:
            return last, args[0]
        return None

    def name(self):
        head, _ = self.split_generic()
        return head.split('::')[-1]

    def qualifier(self):
        head, _ = self.split_generic()
        parts = head.split('::')
        return parts[0] if len(parts) > 1 else None


def split_top(body, sep=','):
    out, depth, cur = [], 0, ''
    for c in body:
        if c in '<({[':
            depth += 1
        elif c in '>)}]':
            depth -= 1
        if c == sep and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += c
    if cur.strip():
        out.append(cur)
    return out


def strip_attrs(s):
    return re.sub(r'#\[[^\]]*\]\s*', '', s)


class Item:
    def __init__(self, kind, name, fields=None, variants=None, source=None):
        self.kind = kind  # struct | tuple | enum
        self.name = name
        self.fields = fields or []      # [(fname, Type)]
        self.variants = variants or []  # [(vname, [Type])]
        self.source = source


def parse_file(path):
    t = open(path).read()
    items = {}
    for m in re.finditer(r'pub (struct|enum) (\w+)(<[^>]*>)?\s*(\{|\()', t):
        kind, name = m.group(1), m.group(2)
        i = m.end() - 1
        op = t[i]
        cl = '}' if op == '{' else ')'
        depth = 0
        j = i
        while True:
            c = t[j]
            if c == op:
                depth += 1
            elif c == cl:
                depth -= 1
                if depth == 0:
                    break
            j += 1
        body = t[i + 1:j]
        body = strip_attrs(body)
        if kind == 'struct' and op == '{':
            fields = []
            for part in split_top(body):
                part = part.strip()
                if not part:
                    continue
                fm = re.match(r'pub (\w+):\s*(.*)$', part, re.S)
                fields.append((fm.group(1), Type(fm.group(2))))
            items[name] = Item('struct', name, fields=fields, source=path)
        elif kind == 'struct':
            fields = []
            for k, part in enumerate(split_top(body)):
                part = part.strip()
                if not part:
                    continue
                part = re.sub(r'^pub\s+', '', part)
                fields.append((str(k), Type(part)))
            items[name] = Item('tuple', name, fields=fields, source=path)
        else:
            variants = []
            for part in split_top(body):
                part = part.strip()
                if not part:
                    continue
                vm = re.match(r'(\w+)\s*(\((.*)\))?$', part, re.S)
                vname = vm.group(1)
                payload = [Type(a) for a in split_top(vm.group(3) or '')] if vm.group(2) else []
                variants.append((vname, payload))
            items[name] = Item('enum', name, variants=variants, source=path)
    return items
