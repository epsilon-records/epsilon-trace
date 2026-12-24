"""Local RayKit SDK. Install the matching ray-tracer executable on PATH."""

import subprocess
from functools import lru_cache
from threading import BoundedSemaphore

from pydantic import BaseModel, ConfigDict, Field, ValidationError, field_validator

_slot = BoundedSemaphore(1)


class RenderError(RuntimeError):
    """Stable error code shared by the SDK and servers."""


def _run(*args: str) -> bytes:
    try:
        return subprocess.run(
            ["ray-tracer", *args],
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            timeout=30,
        ).stdout
    except subprocess.TimeoutExpired:
        raise RenderError("timeout") from None
    except (OSError, subprocess.CalledProcessError):
        raise RenderError("renderer_unavailable") from None


@lru_cache(maxsize=1)
def scenes() -> tuple[str, ...]:
    """Return all bundled scene identifiers."""
    return tuple(_run("scenes").decode().splitlines())


class Preview(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    scene: str = Field(max_length=64, examples=["sphere"])
    width: int = Field(default=160, ge=1, le=512)
    height: int = Field(default=90, ge=1, le=512)

    @field_validator("scene")
    @classmethod
    def known(cls, value: str) -> str:
        if value not in scenes():
            raise ValueError("unknown scene")
        return value

    def jpeg(self) -> bytes:
        if not _slot.acquire(blocking=False):
            raise RenderError("busy")
        try:
            return _run("preview", self.scene, str(self.width), str(self.height))
        finally:
            _slot.release()


def render(scene: str, width: int = 160, height: int = 90) -> bytes:
    """Return a JPEG or raise RenderError."""
    try:
        return Preview(scene=scene, width=width, height=height).jpeg()
    except ValidationError:
        raise RenderError("invalid_request") from None
