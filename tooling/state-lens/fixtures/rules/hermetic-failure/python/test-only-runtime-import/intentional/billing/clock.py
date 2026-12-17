from datetime import datetime
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from freezegun.api import FrozenDateTimeFactory


def tick(frozen: "FrozenDateTimeFactory") -> datetime:
    frozen.tick()
    return datetime.now()
