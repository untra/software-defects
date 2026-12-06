# SMELL: per-request data written into a shared singleton, unguarded.
# (cross-boundary state exposure x lack of input validation)
class Config:                        # one shared instance for the whole process
    locale = "en"
cfg = Config()
def handle(req):
    cfg.locale = req.params["locale"]   # unvalidated, and shared by all requests
    return render(cfg)                  # another request's locale bleeds in here

# RIGHT: validate, and keep per-request state out of shared singletons.
ALLOWED = {"en", "es", "fr"}
def handle(req):
    loc = req.params.get("locale", "en")
    if loc not in ALLOWED:
        loc = "en"
    return render(locale=loc)           # local to this request; nothing shared