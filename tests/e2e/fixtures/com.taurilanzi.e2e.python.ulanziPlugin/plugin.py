# The main service of the Python test plugin, with the websockets package the bundled Python
# carries, as Ulanzi Studio's does.
import asyncio
import json
import sys

import websockets

PLUGIN = "com.taurilanzi.e2e.python"


async def main(address: str, port: str) -> None:
    async with websockets.connect(f"ws://{address}:{port}") as socket:
        await socket.send(json.dumps({"code": 0, "cmd": "connected", "uuid": PLUGIN}))
        version = ".".join(map(str, sys.version_info[:2]))
        await socket.send(json.dumps({"cmd": "logMessage", "uuid": PLUGIN, "key": "", "actionid": "", "message": f"python {version}", "level": "info"}))
        received = {}
        async for text in socket:
            message = json.loads(text)
            if "code" in message or message.get("cmd") not in ("keydown", "run", "keyup"):
                continue
            placement = message["actionid"]
            events = received.setdefault(placement, [])
            events.append(message["cmd"])
            if message["cmd"] == "keyup":
                await socket.send(json.dumps({
                    "cmd": "setSettings",
                    "uuid": message["uuid"],
                    "key": message["key"],
                    "actionid": placement,
                    "settings": {"events": events},
                }))


asyncio.run(main(*sys.argv[1:3]))
