"""Minimal MCP (Model Context Protocol) stdio server — Python standard library only.

Implements what a tools-only server needs: initialize, ping, tools/list, tools/call.
Messages are newline-delimited JSON-RPC 2.0 on stdin/stdout (MCP stdio transport).
Tool input schemas are derived from function type hints; descriptions from docstrings.
"""
from __future__ import annotations

import inspect
import json
import sys
import traceback
import types
import typing
from typing import Any, Callable

SUPPORTED_VERSIONS = ["2025-06-18", "2025-03-26", "2024-11-05"]


def _schema(tp: Any) -> dict:
    origin = typing.get_origin(tp)
    args = typing.get_args(tp)
    if tp is Any or tp is inspect.Parameter.empty:
        return {}
    if origin in (typing.Union, types.UnionType):
        non_null = [a for a in args if a is not type(None)]
        if len(non_null) == 1:
            return _schema(non_null[0])
        return {"anyOf": [_schema(a) for a in non_null]}
    if tp is str:
        return {"type": "string"}
    if tp is bool:
        return {"type": "boolean"}
    if tp is int:
        return {"type": "integer"}
    if tp is float:
        return {"type": "number"}
    if tp is dict or origin is dict:
        return {"type": "object"}
    if tp is list or origin is list:
        return {"type": "array", "items": _schema(args[0])} if args else {"type": "array"}
    return {}


class MiniMCP:
    def __init__(self, name: str, version: str = "0.1.0") -> None:
        self.name = name
        self.version = version
        self.tools: dict[str, tuple[Callable, dict]] = {}

    def tool(self) -> Callable[[Callable], Callable]:
        def register(fn: Callable) -> Callable:
            hints = typing.get_type_hints(fn)
            props, required = {}, []
            for pname, param in inspect.signature(fn).parameters.items():
                props[pname] = _schema(hints.get(pname, Any))
                if param.default is inspect.Parameter.empty:
                    required.append(pname)
            spec = {
                "name": fn.__name__,
                "description": inspect.cleandoc(fn.__doc__ or ""),
                "inputSchema": {"type": "object", "properties": props, "required": required},
            }
            self.tools[fn.__name__] = (fn, spec)
            return fn
        return register

    # ------------------------------------------------------------------ protocol
    def _handle(self, msg: dict) -> dict | None:
        method, params, msg_id = msg.get("method"), msg.get("params") or {}, msg.get("id")
        if msg_id is None:  # notification (e.g. notifications/initialized)
            return None
        if method == "initialize":
            requested = params.get("protocolVersion")
            version = requested if requested in SUPPORTED_VERSIONS else SUPPORTED_VERSIONS[0]
            result = {"protocolVersion": version, "capabilities": {"tools": {}},
                      "serverInfo": {"name": self.name, "version": self.version}}
        elif method == "ping":
            result = {}
        elif method == "tools/list":
            result = {"tools": [spec for _, spec in self.tools.values()]}
        elif method == "tools/call":
            name = params.get("name")
            if name not in self.tools:
                return {"jsonrpc": "2.0", "id": msg_id, "error": {"code": -32602, "message": f"Unknown tool: {name}"}}
            fn, _ = self.tools[name]
            try:
                value = fn(**(params.get("arguments") or {}))
                text = value if isinstance(value, str) else json.dumps(value, indent=1, default=str)
                result = {"content": [{"type": "text", "text": text}], "isError": False}
            except Exception as exc:  # tool errors are reported to the model, not as protocol errors
                traceback.print_exc(file=sys.stderr)
                result = {"content": [{"type": "text", "text": f"Error: {exc}"}], "isError": True}
        else:
            return {"jsonrpc": "2.0", "id": msg_id, "error": {"code": -32601, "message": f"Method not found: {method}"}}
        return {"jsonrpc": "2.0", "id": msg_id, "result": result}

    def run(self) -> None:
        out = sys.stdout
        for line in sys.stdin:
            line = line.strip()
            if not line:
                continue
            try:
                msg = json.loads(line)
            except json.JSONDecodeError:
                resp = {"jsonrpc": "2.0", "id": None, "error": {"code": -32700, "message": "Parse error"}}
            else:
                resp = self._handle(msg) if isinstance(msg, dict) else None
            if resp is not None:
                out.write(json.dumps(resp) + "\n")
                out.flush()
