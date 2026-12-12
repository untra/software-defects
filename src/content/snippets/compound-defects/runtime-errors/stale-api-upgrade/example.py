# SMELL: a mixin assumes a method a dependency upgrade renamed/removed.
# (macro / mixin misuse x version / library mismanagement)
class Audited(Base):
    def save(self):
        self.log_change()       # provided by Base... until v3 renamed it
        super().save()          # AttributeError the first time this path runs

# RIGHT: pin the contract and adapt at the seam, not deep in a mixin.
class Audited(Base):
    def save(self):
        getattr(self, "log_change", self._audit_fallback)()
        super().save()