"""Run against installed Python wheel and ray-tracer executable."""

import asyncio
import base64
import io
import json
from pathlib import Path
import subprocess
import tempfile

from fastapi.testclient import TestClient
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from openapi_spec_validator import validate
from PIL import Image
import raykit
from raykit.api import app

params = dict(scene="sphere", width=24, height=12)
bad = [
    {"scene": "../LICENSE"},
    {"scene": "sphere", "output": "file.jpg"},
    {"scene": "sphere", "width": True},
    {"scene": "sphere", "height": 513},
    {"scene": "sphere", "width": 0},
    {"scene": "sphere", "obj": "/etc/passwd"},
]


async def check_mcp(names, data):
    async with stdio_client(StdioServerParameters(command="raykit-mcp")) as streams:
        async with ClientSession(*streams) as client:
            await client.initialize()
            assert {t.name for t in (await client.list_tools()).tools} == {
                "list_scenes",
                "render",
            }
            assert (
                json.loads((await client.call_tool("list_scenes", {})).content[0].text)
                == names
            )
            for request in bad:
                assert (await client.call_tool("render", request)).isError
            result = await client.call_tool("render", params)
            assert not result.isError, result
            assert result.content[0].mimeType == "image/jpeg"
            assert base64.b64decode(result.content[0].data) == data


def main():
    client = TestClient(app, base_url="http://localhost")
    schema = client.get("/openapi.json").json()
    validate(schema)
    responses = schema["paths"]["/render"]["post"]["responses"]
    for code, response in responses.items():
        assert list(response["content"]) == [
            "image/jpeg" if code == "200" else "application/json"
        ]
    assert schema == json.loads(Path("docs/openapi.json").read_text())
    names = list(raykit.scenes())
    assert client.get("/scenes").json() == names
    data = raykit.render(**params)
    image = Image.open(io.BytesIO(data))
    image.load()
    assert image.size == (24, 12) and image.format == "JPEG"
    assert data == subprocess.check_output(
        ["ray-tracer", "preview", "sphere", "24", "12"]
    )
    response = client.post("/render", json=params)
    assert (
        response.headers["content-type"] == "image/jpeg" and response.content == data
    ), response.text[:100]
    for request in bad:
        result = client.post("/render", json=request)
        assert result.status_code == 422 and result.json() == {
            "error": "invalid_request"
        }
    assert client.post("/render", json={"scene": "x" * 4096}).status_code == 413
    assert client.post("/render", content="{}").status_code == 415
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(
            ["raykit-tui"],
            cwd=folder,
            input=f"{names.index('sphere') + 1}\n24\n12\nq\n",
            text=True,
            check=True,
            stdout=subprocess.PIPE,
        )
        assert Path(folder, "sphere-24x12.jpg").read_bytes() == data
    asyncio.run(check_mcp(names, data))
    print("OpenAPI, SDK, CLI, HTTP, terminal and MCP passed")


if __name__ == "__main__":
    main()
