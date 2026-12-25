"""Loopback HTTP server."""

from importlib.metadata import version
from typing import Literal

import uvicorn
from fastapi import APIRouter, FastAPI, Request, Response
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from pydantic import BaseModel
from starlette.middleware.trustedhost import TrustedHostMiddleware

from . import Preview, RenderError, scenes

# The contract version. See docs/api-versioning.md before changing it.
API_VERSION = "1.0.0"
POLICY = "https://github.com/epsilon-records/raykit/blob/master/docs/api-versioning.md"
# Paths that predate /v1. They keep working until the sunset date.
LEGACY = {"/scenes", "/render"}
DEPRECATED = "@1798070400"  # 2026-12-24
SUNSET = "Fri, 24 Dec 2027 00:00:00 GMT"

app = FastAPI(title="RayKit", version=API_VERSION, docs_url=None, redoc_url=None)
v1 = APIRouter()
app.add_middleware(TrustedHostMiddleware, allowed_hosts=["localhost", "127.0.0.1"])


class Error(BaseModel):
    error: str


class Version(BaseModel):
    api: str
    major: Literal["v1"]
    package: str


def failure(code, status):
    return JSONResponse({"error": code}, status_code=status)


@app.middleware("http")
async def limit(request: Request, call_next):
    if request.method == "POST":
        if (
            request.headers.get("content-type", "").split(";")[0].strip().lower()
            != "application/json"
        ):
            return failure("invalid_request", 415)
        size = 0
        chunks = []
        async for part in request.stream():
            size += len(part)
            if size > 4096:
                return failure("invalid_request", 413)
            chunks.append(part)
        request._body = b"".join(chunks)
    return await call_next(request)


# Registered last, so it also labels responses that other middleware returns early.
@app.middleware("http")
async def label(request: Request, call_next):
    response = await call_next(request)
    path = request.url.path
    if path in LEGACY or path.startswith("/v1/"):
        response.headers["X-API-Version"] = API_VERSION
    if path in LEGACY:
        response.headers["Deprecation"] = DEPRECATED
        response.headers["Sunset"] = SUNSET
        response.headers["Link"] = (
            f'</v1{path}>; rel="successor-version", <{POLICY}>; rel="deprecation"'
        )
    return response


@app.exception_handler(RequestValidationError)
async def invalid(request, exc):
    return failure("invalid_request", 422)


@app.exception_handler(RenderError)
async def failed(request, exc):
    return failure(str(exc), 504 if str(exc) == "timeout" else 503)


errors = {status: {"model": Error} for status in (503, 504)}


@v1.get("/scenes", responses=errors)
def catalog() -> list[str]:
    return list(scenes())


class JPEG(Response):
    media_type = "image/jpeg"


@v1.post(
    "/render",
    response_class=Response,
    responses={
        **errors,
        200: {
            "content": {
                "image/jpeg": {"schema": {"type": "string", "format": "binary"}}
            }
        },
        **{status: {"model": Error} for status in (413, 415, 422)},
    },
)
def render(request: Preview) -> Response:
    return JPEG(request.jpeg())


@v1.get("/version")
def api_version() -> Version:
    return Version(api=API_VERSION, major="v1", package=version("epsilon-raykit"))


app.include_router(v1, prefix="/v1")
# Aliases rather than redirects, because many clients do not follow a 308.
app.add_api_route("/scenes", catalog, include_in_schema=False)
app.add_api_route("/render", render, methods=["POST"], include_in_schema=False)


def main():
    scenes()
    uvicorn.run(app, host="127.0.0.1", port=8000, limit_concurrency=16)
