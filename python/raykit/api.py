"""Loopback HTTP server."""

import uvicorn
from fastapi import FastAPI, Request, Response
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from pydantic import BaseModel
from starlette.middleware.trustedhost import TrustedHostMiddleware

from . import Preview, RenderError, scenes

app = FastAPI(title="RayKit", version="0.1.0", docs_url=None, redoc_url=None)
app.add_middleware(TrustedHostMiddleware, allowed_hosts=["localhost", "127.0.0.1"])


class Error(BaseModel):
    error: str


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


@app.exception_handler(RequestValidationError)
async def invalid(request, exc):
    return failure("invalid_request", 422)


@app.exception_handler(RenderError)
async def failed(request, exc):
    return failure(str(exc), 504 if str(exc) == "timeout" else 503)


errors = {status: {"model": Error} for status in (503, 504)}


@app.get("/scenes", responses=errors)
def catalog() -> list[str]:
    return list(scenes())


class JPEG(Response):
    media_type = "image/jpeg"


@app.post(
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


def main():
    scenes()
    uvicorn.run(app, host="127.0.0.1", port=8000, limit_concurrency=16)
