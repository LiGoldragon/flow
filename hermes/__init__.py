"""Flow's part in Hermes, for the sessions of its flows: the system prompt of
each request is the flow's own, and the tool its calls to Flow.

Where a plugin fails at a request, Hermes sends that with its own prompt, and
says nothing. So a request of a flow that cannot be given the flow's prompt is
emptied here, and fails; and Flow asks, before each prompt, whether it takes.
Where a plugin fails as it is loaded, Hermes goes on without it. So the hooks,
which it runs all the same, find Flow by what is set here last, and forbid the
turn where it is not. And a request can pass by a plugin that is being loaded,
or was unloaded since: so each model has a name in the settings that no provider
knows, and only here is it given the true one."""

import itertools
import json
import os
import pathlib
import subprocess

from hermes_cli.middleware import apply_llm_request_middleware
from hermes_cli.plugin_session import in_delegated_child, session_client


def begins(content, prompt):
    """What a system message holds, with this for its text."""
    return [content[-1] | {"text": prompt}] if isinstance(content, list) and content else prompt


def chat_completions(request, prompt):
    first, *rest = request.get("messages") or [{}]
    if first.get("role") not in ("system", "developer"):
        first, rest = {"role": "system"}, request.get("messages") or []
    return {"messages": [first | {"content": begins(first.get("content"), prompt)}, *rest]}


def anthropic_messages(request, prompt):
    """A sign-in of Claude Code's is served where its own words come first."""
    system = request.get("system")
    named = [block for block in system[:1] if "You are Claude Code" in block["text"]] if isinstance(system, list) else []
    return {"system": [*named, *begins(system, prompt)] if named else begins(system, prompt)}


def codex_responses(request, prompt):
    """A model from GPT-6.2 on has it in a message: the first, but for what was compacted."""
    items = request.get("input") or []
    compacted = list(itertools.takewhile(lambda item: item.get("type") == "compaction", items))
    first, *rest = items[len(compacted):] or [{}]
    if first.get("role") != "developer":
        return {"instructions": prompt}
    ours = first | {"content": [{"type": "input_text", "text": prompt}]}
    return {"input": [*compacted, ours, *rest]} | {name: prompt for name in ["instructions"] if name in request}


KINDS = {kind.__name__: kind for kind in (chat_completions, anthropic_messages, codex_responses)}

# Where Hermes puts its own prompt, in a request of each kind.
OWN = "what Hermes would have said"
BLOCKS = [{"type": "text", "text": OWN}]
DEVELOPER = [{"role": "developer", "content": [{"type": "input_text", "text": OWN}]}]
REQUESTS = {
    "chat_completions": [{"messages": [{"role": role, "content": own}]} for role in ("system", "developer") for own in (OWN, BLOCKS)],
    "anthropic_messages": [{"system": OWN}, {"system": BLOCKS}],
    "codex_responses": [{"instructions": OWN}, {"input": DEVELOPER}, {"instructions": OWN, "input": DEVELOPER}],
}


class Flow:
    def __init__(self, ctx):
        self.directory = pathlib.Path(ctx.get_config("directory"))
        self.tool = ctx.get_config("tool")
        self.mark = ctx.get_config("mark")

    def own(self, session, end):
        """A file of this session's flow: its FlowId is the identifier's beginning."""
        return self.directory / f"{self.flow(session)}.{end}"

    def flow(self, session):
        return session.removeprefix("local-")[:6]

    def gives(self, request, session_id="", api_mode="", **_):
        """The request to the true model, with the flow's prompt; one with nothing in it leaves Hermes's own."""
        try:
            file = self.own(session_id, "md")
            request = request | {"model": request["model"].removeprefix(self.mark)}
            if not file.exists() and (in_delegated_child() or (session_client() or {}).get("name") != "flow"):
                return {"request": request}
            prompt = file.read_text()
            return {"request": request | KINDS[api_mode](request, prompt) if prompt else request}
        except Exception:
            return {"request": {}}

    def takes(self, params, *, session_id, **_):
        """Whether this session has its flow's prompt here; what does not take is an error."""
        file = self.own(session_id, "md")
        if not file.exists():
            return False
        prompt, model = file.read_text(), {"model": params["model"]}
        for kind, requests in REQUESTS.items():
            for request in requests if prompt else []:
                tried = apply_llm_request_middleware(request | model, session_id=session_id, api_mode=kind).payload
                if tried.get("model") == params["model"]:
                    raise RuntimeError(f"a provider may know {params['model']}, so a request could pass Flow by: the settings are to name it with {self.mark} before it")
                tried = json.dumps(tried)
                if json.dumps(prompt) not in tried or OWN in tried:
                    raise RuntimeError(f"the flow's prompt does not take the place of Hermes's in a request of {kind}")
        return True

    def served(self, method, session="", **params):
        """What Flow's MCP server answers, asked by this session's flow."""
        by = {"FLOW_ID": self.flow(session), "FLOW_SOCKET": str(self.own(session, "sock"))}
        asked = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
        ran = subprocess.run(self.tool, input=asked + "\n", env=os.environ | by, capture_output=True, text=True)
        return json.loads(ran.stdout)["result"]

    def answers(self, args, *, session_id="", **_):
        answer = self.served("tools/call", session_id, arguments=args)
        text = answer["content"][0]["text"]
        return json.dumps({"error": text}) if answer["isError"] else text


def register(ctx):
    flow = Flow(ctx)
    ctx.register_middleware("llm_request", flow.gives)
    [tool] = flow.served("tools/list")["tools"]
    schema = {"name": tool["name"], "description": tool["description"], "parameters": tool["inputSchema"]}
    ctx.register_tool(tool["name"], "flow", schema, flow.answers)
    ctx.register_rpc("takes", flow.takes)
    subprocess.Popen(ctx.get_config("up"))
    os.environ["FLOW_DIRECTORY"] = str(flow.directory)
