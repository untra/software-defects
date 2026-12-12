# SMELL: on error, default to allowing the request (fail OPEN)
def is_authorized(token):
    try:
        return verify(token)
    except Exception:
        return True            # a verifier outage grants everyone access

# RIGHT: on error, deny (fail CLOSED)
def is_authorized(token):
    try:
        return verify(token)
    except Exception:
        return False