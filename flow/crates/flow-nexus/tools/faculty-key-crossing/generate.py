"""Generate the crossing of every type that holds an Address in a 0.97 Matrix,
or a type 0.98 reshaped (RESHAPED).

usage: generate.py OLD_TREE NEW_TREE > crossing.rs

OLD_TREE is a checkout of the flow worktree at 1818c397 (flow/crates/..,
signal-flow, meta-signal-flow); NEW_TREE the worktree being released.
"""
import sys, os, re, glob
sys.path.insert(0, os.path.dirname(__file__))
from parse import parse_file, Type, Item

OLD, NEW = sys.argv[1], sys.argv[2]

CRATE_DIRS = {
    'flow_ethos': 'flow/crates/flow-ethos/src/generated',
    'signal_flow': 'signal-flow/src/generated',
    'meta_signal_flow': 'meta-signal-flow/src/generated',
    'nexus': 'flow/crates/flow-nexus/src/generated',
}
NEXUS_FILES = ['memory', 'send_tool', 'starter']


def universe(root, nexus_override=None):
    uni = {}
    for crate, d in CRATE_DIRS.items():
        for f in sorted(glob.glob(os.path.join(root, d, '*.rs'))):
            base = os.path.basename(f)[:-3]
            if crate == 'nexus' and base not in NEXUS_FILES:
                continue
            if crate == 'flow_ethos' and base not in ('library', 'delivery'):
                continue
            for name, item in parse_file(f).items():
                uni.setdefault((crate, name), []).append((base, item))
    return uni


old_uni = universe(OLD)
new_uni = universe(NEW)

# --- names ------------------------------------------------------------------

def rename(name):
    n = name.replace('Addresses', 'Faculties').replace('Address', 'Faculty')
    n = n.replace('MetaAspects', 'MetaFaculties')
    return n


def snake_rename(name):
    return name.replace('address', 'faculty')


# --- resolution ---------------------------------------------------------------

def resolve(uni, crate, tname, qualifier):
    """The (crate, name) a type expression names, or None for a foreign type."""
    name = tname
    if qualifier in ('flow_ethos', 'signal_flow', 'meta_signal_flow'):
        order = [qualifier] + [c for c in ('flow_ethos', 'signal_flow', 'meta_signal_flow') if c != qualifier]
    elif qualifier == 'flow_nexus':
        order = ['nexus']
    elif qualifier in ('crate', 'super', None):
        order = [crate]
        if crate == 'flow_ethos':
            pass
    else:
        return None
    for c in order:
        if (c, name) in uni:
            return (c, name)
    return None


def fields_of(item):
    if item.kind in ('struct', 'tuple'):
        return [t for _, t in item.fields]
    out = []
    for _, ts in item.variants:
        out += ts
    return out


def type_refs(uni, key, item):
    crate = key[0]
    refs = set()
    stack = []
    for t in fields_of(item):
        stack.append(t)
    while stack:
        t = stack.pop()
        head, args = t.split_generic()
        if args:
            stack += args
            continue
        qual = t.qualifier()
        r = resolve(uni, crate, t.name(), qual)
        if r:
            refs.add(r)
    return refs


# hits: types that hold an Address (or a type this upgrade rewrites by hand)
LEAF_HITS = {('flow_ethos', 'Address'), ('flow_ethos', 'Aspect')}
MANUAL = {
    # written by hand in faculty_key_upgrade/manual.rs and rows.rs
    ('flow_ethos', 'Address'),
    ('flow_ethos', 'SentBy'),
    ('flow_ethos', 'MetaAspects'),
    ('flow_ethos', 'Aspect'),
    ('flow_ethos', 'FacultyDirectoryEntry'),
    ('meta_signal_flow', 'ConfigureMetaflow'),
    ('signal_flow', 'CallerIdentity'),
    ('nexus', 'Target'),
    # a turn end is held under its own key, which names an Address or a faculty
    ('nexus', 'TurnEndRecord'),
}
# types 0.98 reshaped beyond the Address, though they hold none: crossed
# variant by variant, the reshaped variants named in REBUILT, and so is every
# type that holds one
RESHAPED = {
    # a Task's minutes left it: 0.98 holds its text alone
    ('flow_ethos', 'Request'),
    # a variant appended (the workspace trust refusal), which moves the size
    # of the archive, so a 0.97 value is never read as one of 0.98
    ('signal_flow', 'SpawnRefusalCause'),
}
# types that stand for an Address in a field and are crossed as one
HITS_CACHE = {}


def is_hit(key, seen=()):
    if key in HITS_CACHE:
        return HITS_CACHE[key]
    if key in LEAF_HITS or key in MANUAL or key in RESHAPED:
        HITS_CACHE[key] = True
        return True
    if key in seen:
        return False
    entries = old_uni.get(key)
    if not entries:
        return False
    res = False
    for _, item in entries:
        for r in type_refs(old_uni, key, item):
            if r != key and is_hit(r, seen + (key,)):
                res = True
    HITS_CACHE[key] = res
    return res


ROOTS = [
    # nexus-local generated rows
    'AddressHold', 'AttemptMembership', 'CallerOnlyRegistration', 'Compaction',
    'CurrentLogicalDelivery', 'DeliverCall', 'DeliveryConfiguration', 'Flow',
    'HandoverMemory', 'HandoverReminder', 'LogicalDeliveryEvent',
    'LogicalDeliveryPurpose', 'OrderedReplacement', 'PendingHandover',
    'PendingReap', 'PullOnlyReturn', 'QueueDeliveryAttempt',
    'ScheduledReminder', 'SimplifiedReplyBinding', 'StoredDeliveryRequest',
    'StoredHeartbeatStanding', 'StoredLaunchAttempt', 'StoredLaunchOutcome',
    'StoredMetaHarnessFlagsConfiguration', 'StoredMetaHeartbeatConfiguration',
    'StoredMetaInvestigationConfiguration', 'StoredMetaMetaflowConfiguration',
    'StoredMetaNexusConfiguration', 'StoredMetaProtectedAddressConfiguration',
    'StoredMetaflow', 'StoredMetaflowLock', 'StoredMetaflowProcess',
    'StoredPermaflowHold', 'StoredRestart', 'StoredRole', 'StoredSendOutcome',
    'SuccessorIntent', 'TurnEndRecord', 'FreshLaunchCohort', 'SendCall',
    'OrderedLaunch', 'Replacement',
    # contract types the hand-written rows hold
    'StartRejection', 'ReplaceRejection', 'LaunchProfile', 'LaunchAttempt',
]


def closure():
    out = []
    seen = set()
    stack = []
    for r in ROOTS:
        for crate in ('nexus', 'signal_flow', 'meta_signal_flow', 'flow_ethos'):
            if (crate, r) in old_uni:
                stack.append((crate, r))
    while stack:
        k = stack.pop()
        if k in seen:
            continue
        seen.add(k)
        if not is_hit(k):
            continue
        out.append(k)
        for _, item in old_uni[k]:
            for r in type_refs(old_uni, k, item):
                stack.append(r)
    return sorted(set(out))


# --- emission -----------------------------------------------------------------

OLD_PATH = {
    'flow_ethos': 'old_ethos',
    'signal_flow': 'old_signal',
    'meta_signal_flow': 'old_meta',
    'nexus': 'frozen',
}
NEW_PATH = {
    'flow_ethos': 'flow_ethos',
    'signal_flow': 'signal_flow',
    'meta_signal_flow': 'meta_signal_flow',
    'nexus': 'crate::generated::memory',
}
NEXUS_NEW_FILE = {'send_tool': 'crate::generated::send_tool', 'starter': 'crate::generated::starter', 'memory': 'crate::generated::memory'}

report = []
# removed variants no override places: the generation fails naming each
unplaced = []


def old_path(key):
    if key[0] == 'nexus':
        bases = [b for b, _ in old_uni[key]]
        if 'memory' not in bases and 'send_tool' in bases:
            return f'frozen::send_tool::{key[1]}'
    return f'{OLD_PATH[key[0]]}::{key[1]}'


NEXUS_REGENERATED = ('nexus', 'AddressHold') not in new_uni


def new_key_of(key):
    if key[0] == 'nexus' and not NEXUS_REGENERATED:
        return None
    n = rename(key[1])
    for k in ((key[0], n), (key[0], key[1])):
        if k in new_uni:
            return k
    return None


def new_path(key):
    nk = new_key_of(key)
    if nk is None:
        nk = (key[0], rename(key[1]))
    if nk[0] == 'nexus':
        base = (new_uni.get(nk) or old_uni.get(key) or [('memory', None)])[0][0]
        return f'{NEXUS_NEW_FILE[base]}::{nk[1]}'
    return f'{NEW_PATH[nk[0]]}::{nk[1]}'


def field_name_new(old_item, new_item, idx, fname):
    if new_item is not None and len(new_item.fields) == len(old_item.fields):
        return new_item.fields[idx][0]
    return snake_rename(fname)


def crossing(crate, t, hit_types):
    """True when a field of type `t` is crossed by the trait; else by archive."""
    head, args = t.split_generic()
    last = head.split('::')[-1]
    if last in ('Option', 'Vec', 'Box') and args:
        return crossing(crate, args[0], hit_types)
    r = resolve(old_uni, crate, t.name(), t.qualifier())
    return r is not None and is_hit(r)


def emit_struct(key, item, new_item):
    crate = key[0]
    old, new = old_path(key), new_path(key)
    lines = []
    lines.append(f'impl Crosses for {old} {{')
    lines.append(f'    type Current = {new};')
    lines.append(f'    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {{')
    if item.kind == 'tuple':
        parts = []
        for idx, (f, t) in enumerate(item.fields):
            parts.append(expr(crate, f'self.{f}', t))
        lines.append(f'        Ok({new}({", ".join(parts)}))')
    else:
        lines.append(f'        Ok({new} {{')
        for idx, (f, t) in enumerate(item.fields):
            nf = field_name_new(item, new_item, idx, f)
            lines.append(f'            {nf}: {expr(crate, "self." + f, t)},')
        lines.append('        })')
    lines.append('    }')
    lines.append('}')
    return lines


def expr(crate, access, t, reference=False):
    if crossing(crate, t, None):
        return f'{access}.crosses(context)?'
    return f'cross({access if reference else "&" + access})?'


def emit_enum(key, item, new_item):
    crate = key[0]
    old, new = old_path(key), new_path(key)
    new_variants = {v: ts for v, ts in (new_item.variants if new_item else [])}
    lines = []
    lines.append(f'impl Crosses for {old} {{')
    lines.append(f'    type Current = {new};')
    lines.append(f'    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {{')
    lines.append('        Ok(match self {')
    for v, ts in item.variants:
        nv = rename(v)
        rebuilt = REBUILT.get((key, v))
        if rebuilt:
            names = [f'value{i}' for i in range(len(ts))]
            lines.append(f'            {old}::{v}({", ".join(names)}) => {rebuilt},')
            continue
        override_ = OVERRIDES.get((key[1], v))
        if override_:
            pat = f'{old}::{v}' + ('' if not ts else '(' + ', '.join('_' for _ in ts) + ')')
            lines.append(f'            {pat} => {override_},')
            continue
        if new_item is not None and nv not in new_variants:
            # A stored value of a removed variant must become something: the
            # generator stops until OVERRIDES names what.
            unplaced.append(f'{key[1]}::{v} has no {nv} in {new_path(key)}; name what it becomes in OVERRIDES')
            continue
        if not ts:
            lines.append(f'            {old}::{v} => {new}::{nv},')
        else:
            names = [f'value{i}' for i in range(len(ts))]
            conv = ', '.join(expr(crate, n, t, True) for n, t in zip(names, ts))
            lines.append(f'            {old}::{v}({", ".join(names)}) => {new}::{nv}({conv}),')
    lines.append('        })')
    lines.append('    }')
    lines.append('}')
    return lines


# variants removed in the new contracts and what the old value becomes
OVERRIDES = {
    ('SendRefusal', 'TopicRefused'): 'crate::generated::send_tool::SendRefusal::Unresolved',
    ('Refusal', 'TopicRefused'): 'signal_flow::Refusal::Unresolved',
    ('StartRejection', 'TopicRefused'): 'signal_flow::StartRejection::Undeclared',
    # an answer to the wrong kind of request: 0.98 tracks no request's kind,
    # and refuses an answer it cannot route as unresolved
    ('SendRefusal', 'WrongAnswer'): 'crate::generated::send_tool::SendRefusal::Unresolved',
    ('Refusal', 'WrongAnswer'): 'signal_flow::Refusal::Unresolved',
}

# variants of a RESHAPED type whose payload 0.98 reshaped: the old payload,
# bound as value0, value1, .., and the 0.98 value it becomes
REBUILT = {
    (('flow_ethos', 'Request'), 'Task'): 'flow_ethos::Request::Task(value0.string.clone())',
}


def crossed_by_hand(key, variant):
    """Whether the payload of `variant` of `key` is crossed by a hand rule,
    so its old type is never read as a type of 0.98."""
    return (key, variant) in REBUILT or (key[1], variant) in OVERRIDES


def archive_refs(uni, key, item):
    """The types `item` holds that its crossing reads by archive: all it
    refers to, but the payloads of the variants crossed by a hand rule."""
    if item.kind != 'enum':
        return type_refs(uni, key, item)
    kept = Item('enum', item.name,
                variants=[(v, ts) for v, ts in item.variants if not crossed_by_hand(key, v)])
    return type_refs(uni, key, kept)


def shape(item, renamed=lambda text: text):
    if item.kind == 'enum':
        return ('enum', [(renamed(v), [renamed(t.text) for t in ts]) for v, ts in item.variants])
    return (item.kind, [(renamed(f), renamed(t.text)) for f, t in item.fields])


def shape_differences(keys):
    """Types crossed by their archive bytes must have one shape at both pins."""
    problems = []
    checked = set()
    stack = []
    for key in keys:
        for _, item in old_uni[key]:
            for r in archive_refs(old_uni, key, item):
                if not is_hit(r):
                    stack.append(r)
    while stack:
        key = stack.pop()
        if key in checked:
            continue
        checked.add(key)
        olds = old_uni.get(key)
        news = new_uni.get(key)
        if not olds:
            continue
        if not news:
            problems.append(f'SHAPE: {key} is crossed by archive and absent from the new tree')
            continue
        if shape(olds[0][1], lambda text: snake_rename(rename(text))) != shape(news[0][1]):
            problems.append(f'SHAPE: {key} differs between the pins')
        for r in type_refs(old_uni, key, olds[0][1]):
            stack.append(r)
    return problems


def payload_differences(keys):
    """A field or variant payload a generated crossing reads by archive must
    be declared alike at both pins: a payload 0.98 retyped is named in
    REBUILT or OVERRIDES."""
    problems = []
    for key in keys:
        if key in MANUAL:
            continue
        nk = new_key_of(key)
        if nk is None:
            continue
        crate = key[0]
        old_item, new_item = old_uni[key][0][1], new_uni[nk][0][1]
        if old_item.kind == 'enum' and new_item.kind == 'enum':
            new_variants = dict(new_item.variants)
            pairs = [(v, old_ts, new_variants.get(rename(v)))
                     for v, old_ts in old_item.variants if not crossed_by_hand(key, v)]
        elif old_item.kind == new_item.kind and len(old_item.fields) == len(new_item.fields):
            pairs = [(f, [t], [new_item.fields[i][1]]) for i, (f, t) in enumerate(old_item.fields)]
        else:
            continue
        for name, old_ts, new_ts in pairs:
            if new_ts is None or len(old_ts) != len(new_ts):
                continue
            for old_t, new_t in zip(old_ts, new_ts):
                if crossing(crate, old_t, None):
                    continue
                if snake_rename(rename(old_t.text)) != new_t.text:
                    problems.append(f'SHAPE: {key[1]}.{name} is crossed by archive and retyped: {old_t.text} -> {new_t.text}')
    return problems


def main():
    keys = closure()
    report.extend(shape_differences(keys))
    report.extend(payload_differences(keys))
    out = []
    out.append('// Generated by tools/faculty-key-crossing/generate.py from the 0.97 declarations at 1818c397 and the')
    out.append('// 0.98 declarations of this tree: one `Crosses` for every type that holds an Address or a type 0.98 reshaped.')
    out.append('// Edit the generator or the hand-written crossings in faculty_key_upgrade/manual.rs and rows.rs, never this file. Format with rustfmt after generating.')
    out.append('#![allow(clippy::all)]')
    out.append('use super::{cross, Context, Crosses, Refusal};')
    out.append('use super::frozen;')
    out.append('use ::predecessor_flow_ethos as old_ethos;')
    out.append('use ::predecessor_meta_signal_flow as old_meta;')
    out.append('use ::predecessor_signal_flow as old_signal;')
    out.append('')
    for key in keys:
        if key in MANUAL:
            continue
        entries = old_uni[key]
        # the same name may be declared in several nexus files; the memory one wins
        base, item = entries[0]
        nk = new_key_of(key)
        if nk is None:
            if key[0] != 'nexus' or NEXUS_REGENERATED:
                report.append(f'MISSING in new: {key} -> {new_path(key)}')
            new_item = None
        else:
            new_item = new_uni[nk][0][1]
            if item.kind != new_item.kind:
                report.append(f'KIND differs {key}: {item.kind} vs {new_item.kind}')
            elif item.kind != 'enum' and len(item.fields) != len(new_item.fields):
                report.append(f'FIELDS differ {key}: {[f for f,_ in item.fields]} vs {[f for f,_ in new_item.fields]}')
                new_item = None
        if item.kind == 'enum':
            emitted = emit_enum(key, item, new_item)
        else:
            emitted = emit_struct(key, item, new_item)
        if not any('.crosses(context)' in line for line in emitted):
            # a reshaped type whose every payload crosses by archive or by
            # its hand rule reads no directory
            emitted = [line.replace('(&self, context: &Context)', '(&self, _context: &Context)')
                       for line in emitted]
        out += emitted
        out.append('')
    # a payload read by archive whose declaration moved would be misread:
    # the generation stops, as for an unplaced variant
    misread = [r for r in report if r.startswith('SHAPE: ')]
    if unplaced or misread:
        for line in unplaced:
            sys.stderr.write(f'UNPLACED: {line}\n')
        for line in misread:
            sys.stderr.write(line + '\n')
        sys.exit(1)
    sys.stdout.write('\n'.join(out) + '\n')
    for r in report:
        sys.stderr.write(r + '\n')
    sys.stderr.write(f'{len(keys)} types in the closure, {len([k for k in keys if k in MANUAL])} by hand\n')


main()
