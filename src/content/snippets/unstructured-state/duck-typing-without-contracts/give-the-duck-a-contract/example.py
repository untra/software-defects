from typing import Protocol

class Saveable(Protocol):
    def save(self) -> None: ...

def persist(item: Saveable) -> None:
    item.save()            # type checker verifies item has .save()

# A type that lacks save() is now a mypy error, before runtime.