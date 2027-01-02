"""The runs: python3 runs.py <run> <Claude, Codex, Served, OpenCode or Hermes>. Each is some time in the
life of a thread that is written to, by another and by the living."""

import os
import random
import sys
import threading
import time

from place import Place, Thread, say


def day(place, system, code):
    """A day of messages, up to the handover and into the next flow."""
    first = code.id
    code.takes("The Vision of a run: Done.«It’s [ so.»")
    asked = system.send(code, "Question.«first: which gate?»")
    system.takes(f"{asked} «answered by {first}»")
    code.rests()
    assert asked not in code.row[8], "it was answered"

    say("in a turn, each as it is sent")
    system.send(code, "Order.«WORK:8 mend it.»")
    code.works()
    system.send(code, "Notice.«second: a\ttab, a “quote”, \x1b[31mred, a\rreturn and\n<pasted_content id=1>\na line.»")
    later = system.send(code, "Question.«third: LATER which wall?»")
    task = system.send(code, "Task.{ 1 «fourth: LATER paint it.» }")
    code.types("fifth: his own line")
    place.flow(f"SendSeveral.[ ToSeveral.{{ [ {code.address} {system.address} ] Notice.«sixth: to both.» }} ]", system)
    for words in ["second:", "third:", "fourth:", "fifth:", "sixth:"]:
        code.takes(words)
    system.takes("sixth:")
    code.rests()

    say("in a turn, as a command runs, and as the model is silent")
    for work in ["SHELL", "THINK"]:
        system.send(code, f"Order.«{work}:15 build it.»")
        code.works()
        time.sleep(2)
        for word in ["one", "two"]:
            system.send(code, f"Notice.«{work} {word}: as it is so.»")
        place.until(lambda: code.row[7] == "[]", 5, "its harness has them at once")
        for word in ["one", "two"]:
            code.takes(f"{work} {word}:")
        code.rests()

    say("its address passes to another: what was asked, and is due, is the first one's still")
    open_to = system.send(code, "Question.«moved: LATER which roof?»")
    code.takes("moved:")
    old, other = system.address, Thread(place, "{ Main Audit System }", "Haiku")
    system.moves("{ Main Design System }")
    other.moves(old)
    said = place.flow(f"Send.{{ {old} Result.{{ {open_to} «astray: slate.» }} }}", code)
    assert said == f"Refused.AskedBy.{system.address}", said
    assert open_to in "".join(code.row[4:]), "it is open"
    code.send(system, f"Result.{{ {open_to} «astray no more: slate.» }}")
    system.takes("astray no more:")
    assert open_to not in "".join(code.row[4:]), "it is answered"
    code.send(system, f"Result.{{ {task} «half: painted.» }}")
    assert task in "".join(code.row[4:]), "a Result does not close a Task"
    code.rests()

    say("interrupted, with others writing, and asked no more")
    system.send(code, "Order.«WORK:90 dig.»")
    code.works()
    before = time.time()
    sends = [threading.Thread(target=other.send, args=(code, f"Notice.«beside {at}: it.»")) for at in range(8)]
    for at, send in enumerate(sends):
        send.start()
        if at == 3:
            system.send(code, "Order.«seventh: stop.»", "Interrupt")
    code.takes("seventh:", 20)
    say("after", round(time.time() - before, 1), "s")
    for at in range(8):
        code.takes(f"beside {at}:")
    code.rests()

    say("many at once, with others writing")
    many = [f"many {at}:" for at in range(80)]
    several = " ".join(f"ToOne.{{ {code.address} Notice.«{word} it.» }}" for word in many)
    sends = [threading.Thread(target=other.send, args=(code, f"Notice.«between {at}: it.»")) for at in range(8)]
    sends.insert(0, threading.Thread(target=place.flow, args=(f"SendSeveral.[ {several} ]", system)))
    for send in sends:
        send.start()
        time.sleep(0.02)
    for word in many:
        code.takes(word)
    assert code.together(many), "in one prompt"
    system.takes("Reminder.", 90)
    assert not other.given("Reminder.") and not other.given("astray"), "that is none of its"
    system.send(code, f"Withdrawal.{{ {task} «eighth: never mind.» }}")
    code.takes("eighth:")
    code.rests()
    assert task not in code.row[8].replace("eighth", ""), code.row[8]

    say("an address given up, and taken by another")
    had, gives_up = other.address, f"EditPermaflow.{{ {other.permaflow} NoAddress }}"
    unanswered = other.send(code, "Question.«tenth: LATER whose wall?»")
    code.takes("tenth:")
    place.flow(f"Keep.{{ {had} Text.«the first one's own» }}", other)
    undefines = gives_up.replace("NoAddress", "NoConfiguration")
    for edit in [undefines, gives_up]:
        assert place.flow(edit) == f"Refused.Running.{had}"
    place.flow(f"TakeDown.{had}")
    assert place.flow(gives_up) == f"Refused.Configured.{had}"
    for edit in [undefines, gives_up]:
        assert place.flow(edit) == f"Edited.{other.permaflow}"
    code.takes(f"Withdrawal.{{ {had} {unanswered} «» }}")
    assert place.flow(f"Read.{had}") == f"Refused.UnknownAddress.{had}"
    system.moves(had)
    code.send(system, "Notice.«eleventh: it is yours.»")
    system.takes("eleventh:")
    assert "the first one's own" in place.flow(f"ReadPermaflow.{other.permaflow}")
    assert f"Question.{{ {had} {unanswered}" not in "".join(code.row[4:]), "nobody asks it now"
    code.rests()

    say("near its size")
    system.send(code, "Order.«SIZE:150000 WORK:3 read it all.»")
    code.follows(first)
    code.takes(f"kept by {first}")
    assert code.told("third:") and not code.told("second:"), "what is open, and nothing that is over"
    assert later in code.row[8], code.row[8]
    system.send(code, "Notice.«ninth: welcome.»")
    code.takes("ninth:")
    assert len(place.panes()) == 2 - (code.model == "Sol"), place.panes()


def ends(place, system, code):
    """Turns that end in no usual way: it takes its messages all the same."""
    first = code.id
    system.send(code, "Order.«WORK:60 dig.»")
    code.works()
    time.sleep(2)
    say("Escape")
    code.stops()
    code.rests(20)
    system.send(code, "Notice.«first: after Escape.»")
    code.takes("first:", 20)

    say("interrupted before its model has said a word")
    system.send(code, "Order.«eighth: THINK:30 weigh it.»")
    code.works()
    time.sleep(1)
    system.send(code, "Order.«ninth: go on.»", "Interrupt")
    code.takes("ninth:", 20)
    code.takes("eighth:", 5)
    code.rests()

    say("a model that fails")
    system.send(code, "Order.«FAIL now.»")
    time.sleep(1)
    system.send(code, "Notice.«second: after a fault.»")
    code.takes("second:", 40)
    code.rests()

    say("a harness that is killed in a turn, and a shell of his beside it")
    beside = code.model != "Sol" and place.ask_herdr("pane.split", workspace_id=code.current[2].split(":")[0], direction="right")["result"]["pane"]["pane_id"]
    system.send(code, "Order.«third: WORK:60 dig.»")
    code.works()
    time.sleep(3)
    code.dies()
    system.send(code, "Notice.«fourth: after a kill.»")
    code.takes("fourth:", 60)
    assert code.id == first and code.given("third:"), code.given("third:")
    assert not beside or beside in place.panes(), "his shell stands"
    code.rests()

    say("all of it ends in a turn, and starts again: nobody sends anything")
    system.send(code, "Order.«cut: WORK:30 dig.»")
    code.works()
    time.sleep(8)  # Herdr has written down by then what panes there are
    began = time.time()
    place.boot()
    again = lambda: any(asked["at"] > began and "cut:" in asked["all"] for asked in place.requests() if asked["flow"] == first)
    place.until(again, 60, "its turn is given again")
    place.until(lambda: place.flow("MetaflowsWithIds").count("Awake.") == 2, 30, "both are there")
    system.send(code, "Notice.«fifth: after a boot.»")
    code.takes("fifth:", 60)
    code.stops()
    code.rests()
    system.send(code, "Question.«sixth: still there?»")
    code.takes("sixth:")
    assert code.id == first, "it is the same flow"
    code.rests()
    assert not beside or beside in place.panes(), "his shell stands"

    say("the pair ends in a turn of its, and starts again")
    place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    system.send(code, "Order.«WORK:12 dig.»")
    code.works()
    place.stop()
    place.start()
    system.send(code, "Notice.«seventh: after the pair.»")
    code.takes("seventh:")
    said = place.flow(f"Refresh.{code.address}")
    assert said == f"RefreshDue.{first}", said
    code.follows(first)

    say("killed as it writes its handover")
    second = code.id
    system.send(code, "Order.«SIZE:150000 WRITES:12 read it all.»")
    place.until(lambda: "HandoverRequest" in code.current[5], 30, "it is asked")
    system.send(code, "Notice.«tenth: as it writes.»")
    code.dies()
    system.send(code, "Notice.«eleventh: after that.»")
    code.follows(second)
    code.takes("eleventh:")
    code.takes("tenth:")
    if code.model == "Sol":
        untaken(place, system, code)


def untaken(place, system, code):
    """Hermes begins no flow where its own prompt would stand, and Flow says so."""
    say("a gateway where the flow's prompt does not take")
    third = code.id
    place.until(lambda: third in code.contexts(), 20, "it has begun")
    place.hermes("elsewhere")
    asked = len(place.requests())
    said = place.flow(f"RefreshWith.{{ {code.address} None }}")
    assert "Untaken." in said, said
    say(said)
    system.send(code, "Notice.«twelfth: it waits.»")
    time.sleep(5)
    assert code.id == third and "twelfth:" in code.row[7], code.row
    assert len(place.requests()) == asked, place.requests()[asked:]
    place.hermes()
    system.send(code, "Notice.«thirteenth: mended.»")
    code.takes("twelfth:")
    code.takes("thirteenth:")


def menu(place, system, code):
    """The living has a menu open, at rest and in a turn, or his own editor,
    or his window shows something else, while it is written to."""
    if code.model == "Sol":
        return beside(place, system, code)
    menus = {"Haiku": ["/config", "/status", "/model"], "Luna": ["/model", "/status"], "Terra": ["/models", "/status"]}
    for at, command in enumerate(menus[code.model]):
        say(command)
        if at:
            system.send(code, "Order.«WORK:8 dig.»")
            code.works()
        code.types(command)
        time.sleep(3)
        system.send(code, f"Notice.«waits {at}: for him.»")
        task = system.send(code, f"Task.{{ 30 «undone {at}: paint it.» }}")
        time.sleep(1)  # it is not being put in any more
        system.send(code, f"Withdrawal.{{ {task} «never mind {at}.» }}")
        time.sleep(12)
        assert not code.given(f"waits {at}:"), place.screen(code.pane)
        assert f"waits {at}:" in code.row[7], code.row
        assert task not in "".join(code.row[7:]), "it was withdrawn while it waited"
        say(place.screen(code.pane)[-220:])
        while code.asks():
            code.keys("esc")
            time.sleep(1)
        code.takes(f"waits {at}:", 40)
        code.rests()
        assert not code.given(f"undone {at}:")
    say("he writes his line in his own editor")
    code.keys(*(["ctrl+x", "e"] if code.model == "Terra" else ["ctrl+g"]))
    time.sleep(2)
    system.send(code, "Notice.«beside: his editor.»")
    system.send(code, "Order.«between: him.»", "Interrupt")
    time.sleep(6)
    assert not code.given("beside:") and not code.given("between:"), place.screen(code.pane)
    code.takes("beside:")
    code.takes("between:")
    code.rests()
    code.keys("enter")
    for words in ["edited:", "beside:", "between:"]:
        code.takes(words)
    if code.model == "Terra":
        say("in a turn he looks at another page")
        system.send(code, "Order.«WORK:8 dig.»")
        code.works()
        code.types("/new")
        time.sleep(4)
        assert code.current[5] != "[]", "its turn is not over"
        system.send(code, "Notice.«behind: the page.»")
        code.takes("behind:")
        code.rests()


def beside(place, system, code):
    """What he has open in his window holds back nothing that comes by the
    gateway, and none of it is touched."""
    for at, command in enumerate(["/model", "half a line of his"]):
        say(command)
        code.types(command, enter=command[0] == "/")
        time.sleep(3)
        system.send(code, f"Order.«beside {at}: WORK:3 dig.»")
        code.takes(f"beside {at}:", 20)
        code.works()
        system.send(code, f"Notice.«waits {at}: for nobody.»")
        code.takes(f"waits {at}:", 20)
        code.rests()
        stands = "q close" if command[0] == "/" else command
        assert stands in place.screen(code.pane), place.screen(code.pane)
        while "q close" in place.screen(code.pane):
            code.keys("esc")
            time.sleep(1)
    say("he writes his line in his own editor")
    code.keys("ctrl+g")
    time.sleep(2)
    system.send(code, "Order.«between: him.»", "Interrupt")
    code.takes("between:", 8)
    time.sleep(12)
    say(place.screen(code.pane)[-900:])
    code.keys("enter")
    code.takes("edited:")
    code.rests()


def amid(place, system, code, word):
    """An Order comes in a turn that holds nothing, and its handover then."""
    first = code.id
    assert code.current[5] == "[]", code.current
    system.send(code, f"Order.«{word} paint it.»")
    code.works()
    place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    said = place.flow(f"Refresh.{code.address}")
    assert said == f"RefreshDue.{first}", said
    code.follows(first)
    place.until(lambda: code.told(word), 20, "it is told what the one before may not have read as it wrote")
    code.rests()


def held(place, system, code):
    """What is for a flow alone, and waits for a menu, goes back as it ends."""
    say("a menu open, and the refresh after it: what is for this one alone goes back")
    before = code.id
    place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    code.types("/models" if code.model == "Terra" else "/model")
    time.sleep(3)
    asked = time.time()
    back = place.flow(f"SendFlow.{{ {before} Task.{{ 1 «back: paint it.» }} }}", system)
    assert back.startswith("SentToFlow."), back
    place.until(lambda: place.flow(f"Refresh.{code.address}") == f"RefreshDue.{before}", 20, "it waits for the menu")
    while code.id == before and code.asks():
        code.keys("esc")
        time.sleep(1)
    code.follows(before)
    system.takes(f"Refused.{{ {back[-4:]} UnknownFlow.{before} }}")
    system.send(code, "Notice.«welcome: to the next.»")
    code.takes("welcome:")
    code.settles()
    return asked


def typed(place, system, code):
    """What he types at a refresh: into the turn it waits for, and into the old
    pane as the next one starts."""
    first, pane = code.id, code.pane
    system.send(code, "Notice.«zero: good day.»")
    code.takes("zero:")
    code.settles()
    system.send(code, "Order.«WORK:8 covered: dig.»")
    code.works()
    place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    said = place.flow(f"Refresh.{code.address}")
    assert said == f"RefreshDue.{first}", said
    code.types("first: his line in the turn")
    system.send(code, "Notice.«second: for the one that follows.»")
    said = place.flow(f"SendFlow.{{ {first} Notice.«alone: for this one.» }}", system)
    assert said.startswith("SentToFlow."), said
    code.follows(first)
    code.takes("second:")
    assert list(code.given("alone:")) == [first] and code.told("alone:"), code.given("alone:")
    assert list(code.given("first:")) == [first], code.given("first:")
    assert code.told("first:"), "his line, in the next flow"
    assert code.begins() == ["UserText", "Handover", "AfterHandover", "Address"], code.begins()
    assert not code.told("covered:"), "he had read it as he wrote the handover"
    code.settles()

    say("an Order as it writes its handover, in a turn that began with a Question, answered by then")
    asked = system.send(code, "Question.«gate: SHELL:9 which one?»")
    system.takes(f"{asked} «answered by {code.id}»")
    amid(place, system, code, "wall:")
    ends = {"Haiku": "<task-notification>", "Terra": "<background-result", "Sol": "[IMPORTANT: Background process"}
    if code.model in ends:
        say("and in one that began as a command in the background ended")
        system.send(code, "Order.«roof: BACK:6 build it.»")
        code.works()
        code.rests()
        place.until(lambda: code.id in code.given(ends[code.model]), 30, "it is told of the end")
        amid(place, system, code, "door:")

    asked = 0 if code.model == "Sol" else held(place, system, code)

    say("for the old one alone, as the next one starts, and as both are there")
    before = code.id
    refresh = threading.Thread(target=place.flow, args=(f"RefreshWith.{{ {code.address} None }}",))
    refresh.start()
    time.sleep(1)
    for there in [lambda: True, lambda: code.row[5] != "None"]:
        place.until(there, 30, "the next one")
        said = place.flow(f"SendFlow.{{ {before} Notice.«late: for the old one.» }}", system)
        assert said == f"Refused.Replaced.{before}", said
    refresh.join()
    code.follows(before)
    system.send(code, "Notice.«again: welcome.»")
    code.takes("again:")
    code.settles()

    say("at rest, as the next one starts")
    before, pane = code.id, code.pane
    place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    refresh = threading.Thread(target=lambda: say(place.flow(f"Refresh.{code.address}")))
    refresh.start()
    time.sleep(2)
    code.types("third: WORK:30 his line as it starts", pane=pane)
    system.send(code, "Notice.«fourth: sent as it starts.»")
    refresh.join()
    code.follows(before)
    place.until(lambda: code.id in code.given("third:"), 60, "his line, in the next flow")
    code.takes("fourth:")
    assert code.given("third:")[code.id] == 1, code.given("third:")
    code.stops()
    code.settles()

    say("a next flow that does not start")
    before = code.id
    place.flow(f"Keep.{{ {code.address} Path.{place.root}/gone }}", code)
    said = place.flow(f"Refresh.{code.address}")
    assert said.startswith("NoHandoverFile."), said
    said = place.flow(f"SendFlow.{{ {before} Notice.«fifth: it runs on.» }}", system)
    assert said.startswith("SentToFlow."), said
    code.takes("fifth:")
    assert code.id == before and len(place.panes()) == 2 - (code.model == "Sol"), place.panes()
    say("no handover kept, where it was asked for")
    system.send(code, "Order.«SILENT SIZE:150000 read it all.»")
    system.takes("RefreshFailed.", 60)
    system.send(code, "Notice.«sixth: it runs on.»")
    code.takes("sixth:")
    for word in ["back:", "late:"]:
        assert not code.given(word) and not code.told(word), code.given(word)
    time.sleep(max(0, asked + 65 - time.time()))
    assert not system.given("Reminder."), "what came back is due no more"


def names(place, system, code):
    """Its address is another, in a turn and at rest: it is told so once, its titles are
    that, and who knows it by the one it had reaches it."""
    old, flow = code.address, code.id
    system.send(code, "Order.«WORK:10 dig.»")
    code.works()
    for at, new in enumerate(["{ Flow Code Other }", "{ Main Code Third }"]):
        say(new, ["in its turn", "at rest"][at])
        code.moves(new)
        place.until(lambda: new in place.title(code.pane), 20, "what he sees there has it")
        if code.model != "Sol":
            assert place.labels().count(new) == 1 and old not in place.labels(), place.labels()
        for word in [f"{at} first:", f"{at} next:"]:
            said = place.flow(f"Send.{{ {old} Notice.«{word} by the old one.» }}", system)
            assert said.startswith("Sent."), said
            code.takes(word)
            code.rests()
        assert code.together([f"Address.{new}", f"{at} first:"]), "it is told with what comes next"
        assert not code.together([f"Address.{new}", f"{at} next:"]), "and once"
    assert code.id == flow and list(code.given("dig.").values()) == [1], "its turn went on"

    say("who has it open again, and the next flow, by the old one")
    code.dies()
    place.flow(f"Send.{{ {old} Notice.«awake: it is.» }}", system)
    code.takes("awake:")
    code.rests()
    place.until(lambda: new in place.title(code.pane), 20, "what he sees there has it")
    said = place.flow(f"RefreshWith.{{ {old} Some.Text.«after: go on.» }}")
    assert said.startswith(("RefreshedWith.", "RefreshDue.")), said
    place.until(lambda: code.together([f"Address.{new}", "after:"]), 60, "the next is told it")
    if code.model != "Sol":
        place.until(lambda: place.labels().count(new) == 1, 20, "one pane of that name")

    say("another has the old one, and is reached by it")
    other = Thread(place, old, "Haiku")
    place.flow(f"Send.{{ {old} Notice.«other: it is another’s.» }}", system)
    other.takes("other:")
    assert not code.given("other:")


def storm(place, system, code):
    """Three write to it while it is refreshed and cut by Escape, and then also
    renewed and reset, which cut its turns: what was of these is given again. A
    fourth writes to each of its flows alone: it is given, or its sender knows."""
    keep = lambda: place.flow(f"Keep.{{ {code.address} Text.«the handover» }}", code)
    keep()
    half = time.time() + float(os.environ.get("STORM", 180)) / 2
    over = 2 * half - time.time()
    senders = [system, Thread(place, "{ Main Audit System }", "Haiku"), Thread(place, "{ Flow Design Flow }", "Haiku")]
    sent, cuts, alone = [], [], []

    def writes(sender, name):
        number = 0
        while time.time() < over:
            word = f"{name}{number}:"
            kind = random.choice(["Notice.«%s so.»", "Order.«%s WORK:2»", "Question.«%s which?»"])
            sent.append((time.time(), word, sender, sender.send(code, kind % word), kind[0]))
            number += 1
            time.sleep(random.expovariate(0.4))

    def writes_alone():
        while time.time() < over:
            word, flow = f"d{len(alone)}:", code.id
            alone.append((time.time(), word, flow, place.flow(f"SendFlow.{{ {flow} Notice.«{word} so.» }}", system)))
            time.sleep(random.expovariate(0.4))

    writers = [threading.Thread(target=writes, args=pair) for pair in zip(senders, "abc")]
    writers.append(threading.Thread(target=writes_alone))
    for writer in writers:
        writer.start()
    while time.time() < over:
        time.sleep(random.uniform(3, 14))
        if "Text" not in code.row[3]:
            # A flow that keeps its handover has read what its turn began with.
            keep()
            time.sleep(1)
        flow = code.id
        what = random.choice(["Refresh", "Refresh", "Escape"] + ["Renew", "HarnessReset"] * (time.time() > half))
        if what == "Escape":
            code.escapes()
        else:
            begun = time.time()
            say(what, place.flow(f"{what}.{code.address}", meta=what == "Renew"), "after", flow)
            cuts += [(begun, time.time())] * (what != "Refresh")
    for writer in writers:
        writer.join()
    place.until(lambda: code.row[7] == "[]" and code.current[5] == "[]", 120, "all of it is taken")
    # What an Escape took back before its model had read it, the next one is told.
    last = code.id
    say("Refresh", place.flow(f"RefreshWith.{{ {code.address} None }}"), "after", last)
    code.follows(last)
    assert len(sent) > 40, "they write all the while"
    # Given again, what was of a turn that was cut. Its model had it shortly
    # before, or, where its harness had it alone, both times shortly after.
    cut = lambda at, word: any(at < ended and begun - 20 < code.since(word) < ended + 10 for begun, ended in cuts)
    again = 0
    for at, word, sender, message, kind in sent:
        times = sum(code.given(word).values())
        assert times == 1 or times and cut(at, word) or not times and code.told(word), (word, message, times, "times")
        again += times > 1
        if kind == "Q":
            known = lambda: sender.given(f"{message} «answered") or message in "".join(code.row[4:])
            place.until(known, 20, f"{word} answered, or open")
    say(len(sent), "sent, each given;", again, "given again after a turn was cut")
    refused = back = 0
    for at, word, flow, said in alone:
        there, told = code.given(word), code.told(word)
        if said.startswith("Refused."):
            refused += 1
            assert not there and not told, (word, flow, said, there)
        elif not there and not told:
            back += 1
            place.until(lambda: system.given(f"Refused.{{ {said[-4:]} UnknownFlow.{flow} }}"), 20, f"{word} came back")
        else:
            assert flow in there or not there or cut(at, word), (word, flow, said, there)
    say(len(alone), "to one flow alone:", refused, "refused,", back, "came back")
    place.until(lambda: len(place.panes()) == 4 - (code.model == "Sol"), 60, "one pane to each")


if __name__ == "__main__":
    run, kind = globals()[sys.argv[1]], sys.argv[2]
    place = Place(served=kind == "Served")
    say(run.__name__, kind, place.root, "-", run.__doc__)
    system = Thread(place, "{ Main Direction System }", "Haiku")
    if kind == "Hermes":
        place.hermes()
    code = Thread(place, "{ Flow Code Flow }", {"Claude": "Haiku", "Codex": "Luna", "Served": "Luna", "OpenCode": "Terra", "Hermes": "Sol"}[kind])
    try:
        run(place, system, code)
    except Exception:
        place.show()
        raise
    say("done")
