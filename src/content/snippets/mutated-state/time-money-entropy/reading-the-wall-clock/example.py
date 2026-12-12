from datetime import datetime, timezone

# IMPURE: uses 'now' and the machine's local timezone
def is_expired(token):
    return token.expires_at < datetime.now()   # naive + nondeterministic

# PURE: inject an explicit, timezone-aware 'now'
def is_expired(token, now):
    return token.expires_at < now

is_expired(tok, datetime.now(timezone.utc))