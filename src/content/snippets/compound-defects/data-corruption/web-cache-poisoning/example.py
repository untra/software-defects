# SMELL: cache a response keyed on trusted parts, ignoring an input that shapes it.
# (cache invalidation x unconstrained inputs)
key = request.path                        # ignores the X-Forwarded-Host header...
cache[key] = render(page, host=request.headers["X-Forwarded-Host"])
# attacker sets the header once -> poisoned page served to everyone after.

# RIGHT: key on every input that affects the output, or don't trust it at all.
host = allowlist(request.headers.get("X-Forwarded-Host"))   # vetted
cache[(request.path, host)] = render(page, host=host)