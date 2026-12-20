"""Replay the 74 exact authored addresses on B after a real same-image Take."""
from collections import Counter
from itertools import product
import json
from pathlib import Path
import re
import shutil
import sys

from native import REGISTRIES, isolated_seat, note

KINDS = ("psyche-belief", "mind-belief", "field-belief")
ADDRESS_COUNT = 74
PROJECTION_CHANGES = (12, 18, 1)
FIELDS = (
    "Faculty", "Model", "Workspace", "LeaveOuts", "SystemModules", "PromptModules", "FlowKind",
    "ToolSet", "Continuity", "RefreshMode", "Purpose", "Records", "Effort",
)
DECLARATION = "Configure.PermaflowAtAddress."
ATOM = re.compile(r"[^\s\[\]{}«»]+")


def rows(path):
    text = path.read_text()
    starts = list(re.finditer(r"(?m)^(?:Configure|Remove)[A-Za-z]*\.", text))
    for i, start in enumerate(starts):
        stop = starts[i + 1].start() if i + 1 < len(starts) else len(text)
        yield "\n".join(
            line for line in text[start.start():stop].splitlines()
            if not line.lstrip().startswith(";")
        ).strip()


def parse(text):
    """Independent structural comparison of the Datoms in the authored and held inventory."""
    at = 0

    def spaces():
        nonlocal at
        while at < len(text) and text[at].isspace():
            at += 1

    def item():
        nonlocal at
        lead = ATOM.match(text, at)
        prefix = lead[0] if lead else ""
        if lead:
            at = lead.end()
        opening = text[at:at + 1]
        if opening in ("[", "{"):
            end = "]" if opening == "[" else "}"
            at += 1
            fields = []
            spaces()
            while text[at:at + 1] != end:
                fields.append(item())
                spaces()
            at += 1
            return prefix, opening, tuple(fields)
        if opening == "«":
            start = at + 1
            at = start
            depth = 1
            while depth:
                if at == len(text):
                    raise ValueError("unterminated quotation")
                depth += (text[at] == "«") - (text[at] == "»")
                at += 1
            return prefix + text[start:at - 1]
        if prefix:
            return prefix
        raise ValueError(f"invalid Datom at offset {at}: {text[at:at + 100]!r}")

    spaces()
    result = item()
    spaces()
    assert at == len(text), text[at:at + 100]
    return result


def structure(node, prefix, opening, count=None):
    assert isinstance(node, tuple) and node[:2] == (prefix, opening), node
    result = node[2]
    assert count is None or len(result) == count, node
    return result


def inventory_check(f, declarations, tails):
    expected = {}
    for line in declarations:
        address, faculty, *fields = structure(parse(line), DECLARATION, "{", 13)
        model = structure(address, "", "{", 3)[2]
        assert faculty not in expected, faculty
        expected[faculty] = [faculty, model, *fields]
        assert len(expected[faculty]) == len(FIELDS), line
    for line in tails:
        cmd = line.split(".", 2)[0:2]
        prefix = ".".join(cmd) + "."
        if prefix not in ("Configure.NextModel.", "Configure.NextCodexEndpoint.", "Configure.Amend."):
            continue
        faculty, value = structure(parse(line), prefix, "{", 2)
        entry = expected[faculty]
        if prefix == "Configure.NextModel.":
            entry[1] = value
        elif prefix == "Configure.Amend.":
            if value.startswith("Effort."):
                entry[-1] = value.removeprefix("Effort.")
            elif value.startswith("Add.LeaveOut."):
                feature = value.removeprefix("Add.LeaveOut.")
                leaves = structure(entry[3], "", "[")
                if feature not in leaves:
                    entry[3] = "", "[", (*leaves, feature)
            else:
                raise AssertionError(f"untested authored amendment: {line}")

    actual = {}
    for row in structure(parse(f.meta("b", "PermaflowDefinitions", False)), "PermaflowDefinitions.", "["):
        entry = structure(row, "", "{", len(FIELDS))
        assert entry[0] not in actual, row
        actual[entry[0]] = entry
    assert actual.keys() == expected.keys(), (actual.keys() - expected.keys(), expected.keys() - actual.keys())
    for faculty, values in expected.items():
        diffs = [(k, want, got) for k, want, got in zip(FIELDS, values, actual[faculty]) if want != got]
        assert not diffs, (faculty, diffs)
    roster = f.flow("b", "MetaflowsWithIds")
    entries = structure(parse(roster), "ListedWithIds.", "[")
    assert len(entries) == len(expected), roster
    assert {structure(x, "", "{", 2) for x in entries} == {(key, "Asleep") for key in expected}
    note("READBACK", len(expected), "authored faculties and all", len(FIELDS), "effective fields exact")


def populate(f, old_peer):
    main = f.inputs / "persona/main"
    paths = {}

    def substitute(match):
        original = match[0]
        if original.endswith("curriculum.sock"):
            return str(old_peer)
        if original == "/home/li/primary":
            return str(f.d / "work")
        if original.endswith("/main/links"):
            return str(f.d / "links")
        return paths.setdefault(original, str(f.d / f"inert-{len(paths)}"))

    def inert(line):
        return re.sub(r"/(?:home/li|nix/store|run/user)/[^\s\]}»;]+", substitute, line)

    accepted = Counter()

    def configure(command):
        reply = f.meta("a", inert(command), False)
        assert reply.startswith(("Configured.", "Removed.", "SocketLinkConfigured.")), (
            command[:220], reply,
        )
        accepted[command.split(".")[1]] += 1

    order = ("nexus", "codex-endpoints", "default-codex-server", "domains", "harnesses")
    nexus = list(rows(main / "nexus.datom"))
    configure(nexus[0])
    for name in ("models", "model-efforts", "thresholds", "handover-policies", "harness-hook-events"):
        for command in rows(f.inputs / "persona" / f"{name}.datom"):
            configure(command)
    for command in nexus[1:]:
        configure(command)
    for name in order[1:]:
        for command in rows(main / f"{name}.datom"):
            configure(command)

    addresses = {}
    declarations = []
    tails = []
    held_tails = []
    for path in sorted(main.glob("*.datom")):
        if path.stem in order:
            continue
        commands = list(rows(path))
        has_definitions = any(line.startswith(DECLARATION) for line in commands)
        for line in commands:
            if not line.startswith(DECLARATION):
                tails.append(inert(line))
                if has_definitions:
                    held_tails.append(line)
                else:
                    configure(line)
                continue
            matched = re.match(r"Configure\.PermaflowAtAddress\.\{ (\{ [^{}]+ \}) (\{ [^{}]+ \}) ", line)
            assert matched, line[:220]
            address, faculty = matched.groups()
            assert address not in addresses, address
            addresses[address] = faculty
            declarations.append(inert(line))

            last = re.search(r" (\w+)\.(\w+) \}\s*$", line)
            model = address.split()[-2]
            if last and last[1] != model:
                # Stage the target model before applying its authored effort. The temporary
                # definition carries no features of a harness it has not selected yet.
                interim = line[:last.start()] + " Default }"
                interim = re.sub(r"(\} (?:None|Some\.[^ ]+) )\[[^]]*\]", r"\1[]", interim, count=1)
                configure(interim)
                configure(f"Configure.NextModel.{{ {faculty} {last[1]} }}")
                leaves = re.search(r"\} (?:None|Some\.[^ ]+) \[([^]]*)\]", line)[1].split()
                for feature in leaves:
                    configure(f"Configure.Amend.{{ {faculty} Add.LeaveOut.{feature} }}")
                configure(f"Configure.Amend.{{ {faculty} Effort.{last[1]}.{last[2]} }}")
            else:
                configure(line)
    for line in held_tails:
        configure(line)
    assert len(addresses) == ADDRESS_COUNT, len(addresses)
    note("AUTHORED", sum(accepted.values()), "admissions including staging", dict(accepted))
    return addresses, declarations, tails


def replay(f):
    pins = json.loads((f.inputs / "revisions.json").read_text())
    assert pins == json.loads(Path(__file__).with_name("revisions.json").read_text())
    strict = (f.inputs / "reference/front-matter.datom").read_text().strip()
    assert strict.count("start legacy-harness") == 1
    dual = strict.replace("start legacy-harness", "start skill legacy-harness")

    def roots(labels):
        directories = [f.inputs / source / label for source, label in zip(KINDS, labels)]
        for source, label, root in zip(KINDS, labels, directories):
            assert (root / ".git/HEAD").read_text().strip() == pins[source][label]
        return directories

    old = roots(("base",) * 3)
    old_peer = f.curriculum("a")
    (f.dir("cfg/nexus") / "curriculum.datom").write_text("{ b }\n")
    peer = f.curriculum_pair("cur-cohort", "b", f.dir("run/nexus/b"), f.dir("curstate"), old, strict)
    f.provision("b", (f.d / "sa/flow.sema", peer))
    _, matrix = f.provision("a")
    f.daemon("a")
    f.daemon("b")
    addresses, declarations, tails = populate(f, old_peer)
    state_before = {addr: f.flow("a", f"Current.{addr}") for addr in addresses}
    assert set(state_before.values()) <= {"Current.Unknown", "Current.Asleep"}, state_before

    assert f.meta("a", f"Seal.{f.d}/rb/flow.sock") == f"Sealed.{matrix}"
    assert f.meta("b", f"Take.{matrix}") == "Taken"
    inventory_check(f, declarations, tails)

    def meta(call):
        return f.run([f.curr / "curriculum-meta", call])

    def set_(setting):
        reply = meta(f"Configure.{{ None {setting} }}")
        assert reply.startswith("Configured."), reply

    def case(label, registries, policy, expected, *, current=False):
        for variant, directory in zip(REGISTRIES, registries):
            set_(f"{variant}.{directory}")
        set_(policy)
        observed = " ".join(meta("Observe").split())
        assert all(x in observed for x in ("Ready", "{ edition SingleLine Edition }", "{ visibility legacy-harness }")), observed
        assert ("start skill legacy-harness" in observed) == (policy == dual), observed
        revisions = [(r / ".git/HEAD").read_text().strip() for r in registries]
        if current:
            resolved = f.run(
                [f.curr / "curriculum", "ResolveSources.[ { Notion nexus-start Exact.{ 0 4 0 } } ]"]
            )
            assert resolved.startswith("SourcesResolved.") and revisions[1] in resolved, resolved
            note("RESOLVED", "notion:nexus-start:0.4.0", revisions[1])
        counts = Counter()
        for addr in addresses:
            reply = f.flow("b", f"Rehearse.{{ {addr} Predecessors.0 «Disposable cohort witness» }}")
            if reply.startswith("Rehearsed."):
                result = "Rehearsed"
            elif reply.startswith("RehearseRejected.ContextRefused.ComposerRejected.") and (
                "UnsupportedKey" in reply and "visibility" in reply
            ):
                result = "UnsupportedKey.visibility"
            else:
                result = reply[:500]
            counts[result] += 1
            assert f.flow("b", f"Current.{addr}") == state_before[addr], addr
        note("CASE", label, revisions, dict(counts))
        assert counts == {expected: ADDRESS_COUNT}, (label, counts)
        return counts

    counts = case("strict-old", old, strict, "UnsupportedKey.visibility")
    counts += case("strict-staged", roots(("staged",) * 3), strict, "Rehearsed")
    projection = []
    for i, (source, expected) in enumerate(zip(old, PROJECTION_CHANGES)):
        destination = f.d / f"projection-{i}"
        shutil.copytree(source, destination)
        changes = 0
        for path in destination.rglob("*.md"):
            new, count = re.subn(rb"(?m)^visibility: skill(?=\r?$)", b"visibility: legacy-harness", path.read_bytes())
            if count:
                path.write_bytes(new)
                changes += count
        assert changes == expected, (i, changes)
        projection.append(destination)
    counts += case("strict-projection", projection, strict, "Rehearsed")
    for mixed in product(("base", "staged"), repeat=3):
        counts += case("dual-" + "-".join(mixed), roots(mixed), dual, "Rehearsed")
    counts += case(
        "dual-current", roots(("base", "current", "base")), dual, "Rehearsed", current=True
    )
    note("ALL COHORTS PASS", dict(counts))


def main():
    flow, configure, curriculum, inputs = sys.argv[1:]
    with isolated_seat(flow, configure, curriculum, inputs) as f:
        replay(f)


if __name__ == "__main__":
    main()
