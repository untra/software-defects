class Session:
    def __init__(self, user):
        self.user = user
        # SMELL: is_admin never set; some paths read it -> AttributeError,
        # or a __getattr__ shim quietly returns a truthy default
    def can_delete(self):
        return self.is_admin          # AttributeError, or worse: True

# RIGHT: initialize every field to a safe, explicit default
class Session:
    def __init__(self, user):
        self.user = user
        self.is_admin = False         # deny by default