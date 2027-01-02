"""The place of one run: the built pair, the true Curriculum, Herdr, Claude,
Codex, OpenCode and Hermes, and a played model. What is said of a flow is read
where it is true: what its model was given, in the model's log; what is there,
in its pane."""

import atexit
import contextlib
import json
import os
import pathlib
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
from datetime import datetime

HERE = pathlib.Path(__file__).resolve().parent
BEGAN = time.time()
KINDS = ["Order", "Question", "Notice", "Task", "Result", "Done", "Withdrawal", "Reminder"]
AFTER = r"AfterHandover\.\[.*?\](?=\n\n|$)"


def say(*words):
    print(f"{time.time() - BEGAN:7.1f}", *words, flush=True)


def fields(datom):
    """The members of a struct or of a list, as they are written."""
    depth, quoted, out, word = 0, 0, [], ""
    for letter in datom.strip()[1:-1]:
        quoted += {"«": 1, "»": -1}.get(letter, 0)
        if not quoted:
            depth += {"{": 1, "[": 1, "}": -1, "]": -1}.get(letter, 0)
        if letter.isspace() and not depth and not quoted:
            out, word = out + [word] * bool(word), ""
        else:
            word += letter
    return out + [word] * bool(word)


class Place:
    def __init__(self, served=False):
        self.served = served  # Codex's threads are in one server, and each pane is a window on one
        root = self.root = pathlib.Path(tempfile.mkdtemp(prefix="flow.", dir="/tmp"))
        self.port = 20000 + os.getpid() % 20000
        self.model = root / "model.log"
        self.gateway, self.threads, self.windows = None, None, []
        for name in ["place", "curriculum/state", "flows", "work", "claude", "codex", "opencode", "hermes/plugins", "herdr/agent-detection"]:
            (root / name).mkdir(parents=True)
        outside = {name: value for name, value in os.environ.items() if not re.match("CLAUDE|FLOW_|HERDR|HERMES|CODEX|OPENCODE|XDG_|VISUAL", name)}
        self.environment = outside | {
            "HOME": str(root),
            "PYTHONDONTWRITEBYTECODE": "1",
            "XDG_CONFIG_HOME": str(root),
            "HERDR_CONFIG_PATH": str(HERE / "herdr.toml"),
            "SHELL": "/run/current-system/sw/bin/bash",
            "EDITOR": str(root / "editor"),
            "TERM": "xterm-256color",
            "LANG": "C.UTF-8",
            "__NIXOS_SET_ENVIRONMENT_DONE": "1",
        }
        (root / "editor").write_text("#!/bin/sh\nsleep 10\necho edited: his line > \"$1\"\n")
        (root / "editor").chmod(0o755)
        self.serve([sys.executable, HERE / "model.py", str(self.port), str(self.model)])
        self.harnesses()
        self.curriculum()
        self.herdr()
        for name in ["settings.datom", "programs.datom"]:
            (root / "place" / name).write_text(self.here(name))
        subprocess.run(["flow-compile"], env=self.environment, cwd=root / "place", check=True)
        self.start()

    def here(self, name):
        """A declaration of the runs, as it is for this place."""
        text = (HERE / name).read_text()
        if self.served and name == "programs.datom":
            text = re.sub(r"    \{ Codex\n.*?(?=    \{ OpenCode\n)", lambda _: (HERE / "served.datom").read_text(), text, flags=re.S)
        text = text.replace("PLACE", str(self.root))
        return text.replace(":PORT", f":{self.port}").replace("RUNS", str(HERE))

    def serve(self, command, **where):
        journal = open(self.root / "journal", "a")
        served = subprocess.Popen(command, env=self.environment, stdout=journal, stderr=journal, **where)
        atexit.register(served.kill)
        return served

    def until(self, true, seconds=60, what=""):
        end = time.time() + seconds
        while not (found := true()):
            if time.time() > end:
                self.show()
                raise AssertionError(f"it has not come: {what}")
            time.sleep(0.05)
        return found

    def harnesses(self):
        """As one that is used already: it asks nothing at its start. Claude is as the living has it."""
        root, work = self.root, self.root / "work"
        project = {"hasTrustDialogAccepted": True, "projectOnboardingSeenCount": 5}
        key = {"approved": ["played"], "rejected": []}
        seen = {name: True for name in ["hasCompletedOnboarding", "bypassPermissionsModeAccepted", "hasSeenTasksHint"]}
        known = seen | {"lastOnboardingVersion": "9", "theme": "dark", "customApiKeyResponses": key, "projects": {str(work): project}}
        (root / "claude/.claude.json").write_text(json.dumps(known))
        his = {"editorMode": "vim", "tui": "fullscreen", "theme": "auto"}
        (root / "claude/settings.json").write_text(json.dumps({"skipDangerousModePermissionPrompt": True} | his))
        (root / "codex/config.toml").write_text(self.here("codex-config.toml"))
        model = {"limit": {"context": 200000, "output": 4000}, "variants": [{"id": "medium", "body": {"reasoning": {"effort": "medium"}}}]}
        played = {
            "package": "@opencode/ai/providers/openai-compatible/responses",
            "settings": {"baseURL": f"http://127.0.0.1:{self.port}/v1", "apiKey": "played"},
            "models": {"model": model},
        }
        (root / "opencode/opencode.json").write_text(json.dumps({"providers": {"played": played}}))
        for name in ["claude", "codex", "opencode"]:
            rules = pathlib.Path(os.environ["HERDR_RULES"]) / f"{name}.toml"
            (root / f"herdr/agent-detection/{name}.toml").write_text(rules.read_text() + (HERE / f"{name}.toml").read_text())

    def curriculum(self):
        """Its sources hold two modules, one for each of the two prompts."""
        place = self.root / "curriculum"
        sources = f"RecordsDirectory.{place}"
        for source in ["PsycheRepository", "MindContext", "FieldContext"]:
            (place / source / ".git").mkdir(parents=True)
            (place / source / ".git/HEAD").write_text("0" * 40)
            (place / source / "modules.datom").write_text("[]")
            sources += f" {source}.{place / source}"
        kept = ""
        for number, kind in enumerate(["Intent", "Vision"]):
            file = f"{kind.lower()}/run/{number}.0.0.md"
            (place / "PsycheRepository" / file).parent.mkdir(parents=True)
            front = f"---\ntype: {kind}\nname: run\nversion: {number}.0.0\ndescription: Of a run.\n---\n\n"
            (place / "PsycheRepository" / file).write_text(front + f"The {kind} of a run: Done.«It’s [ so.»")
            kept += f" {{ {{ {kind} run Single.{number} }} {file} }}"
        (place / "PsycheRepository/modules.datom").write_text(f"[{kept} ]")
        reference = pathlib.Path(os.environ["CURRICULUM_REFERENCE"])
        rules = "\n".join((reference / name).read_text() for name in ["front-matter.datom", "kinds.datom"])
        settings = f"[ {sources} RefreshProgram.true RolesFile.None {rules} ]"
        with open(place / "state/curriculum.deployment", "wb") as deployment:
            subprocess.run(["curriculum-compile-deployment"], input=settings.encode(), stdout=deployment, check=True)
        pair = ["curriculum-pair", f"{{ run {place} {place}/state }}", "curriculum-nexus", "curriculum-translator"]
        served = self.serve(pair + "10000 8388608 25 1048576 64".split(), process_group=0)
        atexit.register(os.killpg, served.pid, signal.SIGKILL)  # it ends, and leaves its two
        self.until((place / "curriculum.sock").exists)

    def herdr(self):
        self.terminals = self.serve(["herdr", "--session", "t", "server"])
        self.until((self.root / "herdr/sessions/t/herdr.sock").exists)
        if self.served:
            self.codex()

    def codex(self):
        """Its server, anew where there is one: as a unit has it, which knows no flow."""
        if self.threads:
            self.threads.kill()
            self.threads.wait()
        (self.root / "codex.sock").unlink(missing_ok=True)
        self.environment["CODEX_HOME"] = str(self.root / "codex")
        self.threads = self.serve(["codex", "app-server", "--listen", f"unix://{self.root}/codex.sock"])
        self.until((self.root / "codex.sock").exists, 30, "the server")

    def hermes(self, prompts="flows"):
        """Its gateway, which all its threads are in, until it is there: anew,
        where there is one. It has the tool of the tuning, and the prompts of
        this directory."""
        if self.gateway:
            self.gateway.kill()
            self.gateway.wait()
        home, tool = self.root / "hermes", fields(self.here("programs.datom"))[4]
        text = self.here("hermes.yaml").replace("TOOL", json.dumps(tool, ensure_ascii=False))
        (home / "config.yaml").write_text(text.replace(f"{self.root}/flows", f"{self.root}/{prompts}"))
        (home / "plugins/flow").unlink(missing_ok=True)
        (home / "plugins/flow").symlink_to(HERE.parent / "hermes")
        self.environment["HERMES_HOME"] = str(home)
        self.gateway = self.serve(["hermes", "gateway", "run"])
        there = lambda: subprocess.run(["hermes", "gateway", "attach"], env=self.environment, capture_output=True).returncode == 0
        self.until(there, 30, "the gateway")

    def start(self):
        """The pair, until its last sockets are there."""
        self.pair = []
        for name, sockets in [("flow-nexus", ["nexus", "nexus-meta"]), ("flow-translator", ["tuning", "translator-meta", "translator"])]:
            for path in sockets:
                (self.root / "place" / path).unlink(missing_ok=True)
            self.pair.append(self.serve([name], cwd=self.root / "place"))
            self.until((self.root / "place" / sockets[-1]).exists)

    def stop(self):
        for served in self.pair:
            served.kill()
            served.wait()

    def boot(self):
        """All of it ends at once, and starts again."""
        for served in [*self.pair, self.terminals, *filter(None, [self.gateway, self.threads])]:
            served.kill()
            served.wait()
        for process in self.agents():
            with contextlib.suppress(ProcessLookupError):  # it can have ended as its terminal did
                os.kill(process, 9)
        shutil.rmtree(self.root / "flows")  # it is of the boot before
        (self.root / "herdr/sessions/t/herdr.sock").unlink(missing_ok=True)
        self.herdr()
        self.windows.clear()
        if self.gateway:
            self.hermes()
        self.start()

    def agents(self):
        """The harnesses that run here."""
        found = []
        for process in pathlib.Path("/proc").glob("[0-9]*"):
            try:
                if (process / "cwd").resolve() == self.root / "work" and b"FLOW_ID=" in (process / "environ").read_bytes():
                    found.append(int(process.name))
            except OSError:
                pass
        return found

    def ask_herdr(self, method, **given):
        with socket.socket(socket.AF_UNIX) as stream:
            stream.connect(str(self.root / "herdr/sessions/t/herdr.sock"))
            stream.sendall(json.dumps({"id": "run", "method": method, "params": given}).encode() + b"\n")
            return json.loads(stream.makefile().readline())

    def flow(self, request, by=None, meta=False):
        """Asked by a flow, or by nobody."""
        named = {"FLOW_SOCKET": f"{self.root}/place/translator" + "-meta" * meta}
        if by:
            named = {"FLOW_ID": by.id, "FLOW_SOCKET": f"{self.root}/flows/{by.id}.sock"}
        ran = subprocess.run(["flow", request], env=self.environment | named, capture_output=True, text=True, timeout=200)
        assert ran.returncode == 0, (request, ran.stderr)
        return " ".join(ran.stdout.split())

    def requests(self):
        """What the model was given at each request: the flow, and all its words."""
        return [json.loads(line) for line in open(self.model)] if self.model.exists() else []

    def panes(self):
        """That of each harness. He opens a window of his own on a thread in
        Hermes, which has none."""
        return [pane["pane_id"] for pane in self.ask_herdr("pane.list")["result"]["panes"] if pane["pane_id"] not in self.windows]

    def show(self):
        """What there is to see where a run has failed."""
        for pane in [*self.panes(), *self.windows]:
            say(pane, self.screen(pane))
        for address in re.findall(r"\{ (\{ [\w ]+ \})", self.flow("MetaflowsWithIds")):
            say(self.flow(f"Read.{address}"))
        say("journal:", (self.root / "journal").read_text()[-3000:])

    def labels(self):
        """What Herdr calls each workspace."""
        return [there["label"] for there in self.ask_herdr("workspace.list")["result"]["workspaces"]]

    def title(self, pane):
        """What he sees there, and the title of it."""
        there = self.ask_herdr("pane.get", pane_id=pane)["result"]["pane"]
        return there.get("terminal_title", "") + self.screen(pane)

    def screen(self, pane):
        return "\n" + "\n".join(f"      | {line.rstrip()}" for line in self.lines(pane) if line.strip())

    def lines(self, pane):
        read = self.ask_herdr("pane.read", pane_id=pane, source="visible").get("result", {})
        return read.get("read", read).get("text", "").splitlines()


class Thread:
    """One address, and whichever flow runs there."""

    def __init__(self, place, address, model):
        self.place, self.model, self.window = place, model, (None, None)
        self.permaflow = place.flow("MintPermaflow").removeprefix("Minted.")
        self.moves(address)
        for edit in [f"Model.{model}", "Modules.[ { Intent run Single.0 } { Vision run Single.1 } ]"]:
            place.flow(f"EditPermaflow.{{ {self.permaflow} {edit} }}")
        started = place.flow(f"StartWith.{{ {address} None }}")
        assert started.startswith("StartedWith."), started

    def moves(self, address):
        self.address = address
        self.place.flow(f"EditPermaflow.{{ {self.permaflow} Address.{address} }}")

    @property
    def row(self):
        """Its permaflow: the ID, address, configuration, handover, the flow
        that runs, the next, those before, what waits, what is pending."""
        read = self.place.flow(f"Read.{self.address}")
        assert read.startswith("Permaflow."), read
        return fields(read.removeprefix("Permaflow."))

    @property
    def current(self):
        return fields(self.row[4].removeprefix("Some."))

    @property
    def id(self):
        return self.current[0]

    @property
    def pane(self):
        """Where he sees it: for one in Hermes, the window he opens on it."""
        flow, session, pane = self.current[:3]
        if self.model != "Sol":
            return pane
        if self.window[0] != flow or self.window[1] not in self.place.windows:
            made = self.place.ask_herdr("workspace.create", cwd=str(self.place.root / "work"), env={"HERMES_HOME": self.place.environment["HERMES_HOME"]})
            pane = made["result"]["root_pane"]["pane_id"]
            self.window = flow, pane
            self.place.windows.append(pane)
            self.place.until(lambda: "".join(self.place.lines(pane)).strip(), 20, "a shell")
            self.place.ask_herdr("pane.send_text", pane_id=pane, text=f"hermes --tui --resume {session}")
            self.keys("enter", pane=pane)
            seen = lambda words: any(words in line for line in self.place.lines(pane))
            if self.place.until(lambda: seen(f"}} {flow}") or seen("Help improve"), 30, "his window") and seen("Help improve"):
                self.keys("enter", pane=pane)  # it asks him once whether it may send what it counts: no
                self.place.until(lambda: seen(f"}} {flow}"), 30, "his window")
        return self.window[1]

    def send(self, to, message, by="Send"):
        """Sends as this thread: gives the id."""
        said = self.place.flow(f"{by}.{{ {to.address} {message} }}", self)
        assert re.match(r"(Sent|Interrupted)\.", said), said
        return said[-4:]

    def types(self, line, enter=True, pane=None):
        """The living types there. Where his Enter falls into the moment in which
        a message is put in, he sees his line still there, and presses it again."""
        pane = pane or self.pane
        self.place.ask_herdr("pane.send_text", pane_id=pane, text=line)
        time.sleep(0.4)
        while enter:
            self.keys("enter", pane=pane)
            enter = all(time.sleep(0.7) or self.shows(line, pane) for _ in range(6))

    def shows(self, line, pane):
        """The line stands there still, to be edited."""
        lines = self.place.lines(pane)
        if self.model == "Terra":  # OpenCode's stands in a box, which ends in its last ╹
            end = max((at for at, text in enumerate(lines) if "╹▀" in text), default=0)
            begin = max(at for at in range(end + 1) if at == 0 or "┃" not in lines[at - 1])
            return any(text.strip("┃ ").startswith(line) for text in lines[begin:end])
        if self.model == "Sol":
            lines = [text.strip() for text in lines]
        edited = [text[1:].strip() for text in lines if text[:1] in "❯›"]
        return bool(edited) and edited[-1].startswith(line)

    def stops(self):
        """The living stops its turn: OpenCode asks for the key twice, and in
        Claude the first only leaves the letters of vim."""
        pane = self.pane
        for _ in range(1 + (self.model in ["Terra", "Haiku"])):
            self.keys("ctrl+c" if self.model == "Sol" else "esc", pane=pane)
            time.sleep(0.3)

    def asks(self):
        """A menu is open in it, as Herdr sees it."""
        seen = self.place.ask_herdr("agent.get", target=f"flow-{self.id}")
        return seen["result"]["agent"]["agent_status"] == "blocked"

    def escapes(self):
        """The living stops it. Before its model has said a word, that puts what
        it was given back before him: he sends it again."""
        pane = self.pane
        self.stops()
        time.sleep(1)
        if any(self.shows(start, pane) for start in ["[Pasted", "UserText.", "Handover.", *(f"{kind}." for kind in KINDS)]):
            say("he sends it again")
            self.keys("enter", pane=pane)

    def dies(self):
        """Its harness is killed, and Herdr has seen it. That of all in Hermes
        is their gateway: whoever serves it starts it again."""
        if self.model == "Sol":
            return self.place.hermes()
        pane = self.place.ask_herdr("pane.process_info", pane_id=self.pane)["result"]["process_info"]
        for process in pane["foreground_processes"]:
            os.kill(process["pid"], 9)
        time.sleep(3)

    def keys(self, *keys, pane=None):
        self.place.ask_herdr("pane.send_keys", pane_id=pane or self.pane, keys=list(keys))

    def given(self, words):
        """How often the model of each of its flows was given these words, not
        counting what it was told of the flow before."""
        return {flow: count for flow, text in self.contexts().items() if (count := text.count(words))}

    def since(self, words):
        """When its model was first given these."""
        return next(request["at"] for request in self.place.requests() if words in request["all"])

    def contexts(self):
        ours = f"\n\nPermaflowId.{self.permaflow}\n\n"
        last = {request["flow"]: request["all"] for request in self.place.requests() if ours in request["all"]}
        return {flow: re.sub(AFTER, "", text, flags=re.S) for flow, text in last.items()}

    def together(self, words):
        """Whether it was given all of these in one prompt."""
        prompts = (prompt for text in self.contexts().values() for prompt in text.split("\x1e"))
        return any(all(word in prompt for word in words) for prompt in prompts)

    def told(self, words):
        """Whether one of its flows was told this of the flow before."""
        return any(words in part for request in self.place.requests() for part in re.findall(AFTER, request["all"], re.S))

    def begins(self):
        """What its flow's first prompt is made of, in its order."""
        began = next(request["all"] for request in self.place.requests() if f"\n\nFlowId.{self.id}\n\n" in request["all"])
        return re.findall(r"^\x1e?(UserText|Handover|AfterHandover|Address)\.", began, re.M)

    def takes(self, words, seconds=60):
        """Waits until its model has this, once."""
        given = self.place.until(lambda: self.given(words), seconds, f"{words} at {self.address}")
        assert list(given.values()) == [1], (words, given)

    def rests(self, seconds=60):
        """Waits until its turn is over: all it was given is of that turn no more."""
        self.place.until(lambda: self.current[5] == "[]", seconds, f"{self.address} rests")

    def settles(self):
        """Waits until the Nexus has seen it at rest too, a little later."""
        self.rests()
        time.sleep(6)

    def works(self):
        self.place.until(lambda: self.current[5] != "[]", 20, f"{self.address} works")

    def archived(self, flow):
        """Whether Claude's session of this flow is marked so that his app shows it no more:
        it does, where the transcript is younger than the mark says."""
        for mark in (self.place.root / "claude/projects").glob(f"*/{flow}*/archived.json"):
            at = datetime.fromisoformat(json.loads(mark.read_text())["at"]).timestamp()
            return mark.parent.with_suffix(".jsonl").stat().st_mtime <= at
        return False

    def follows(self, before, seconds=90):
        """Waits until another flow runs there, with the pane of the one before closed."""
        self.place.until(lambda: self.id != before, seconds, f"the next of {before}")
        if self.model == "Haiku":
            self.place.until(lambda: self.archived(before), 20, f"the mark of {before}")
            assert not self.archived(self.id), "the session that runs is marked as over"
        say("the next flow", self.id, "after", before)
