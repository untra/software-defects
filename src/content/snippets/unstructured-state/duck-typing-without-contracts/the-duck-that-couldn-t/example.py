# Works for files, breaks for the StringIO someone passes later
def archive(f):
    f.flush()
    f.fileno()        # AttributeError: StringIO has no fileno()

# The bug only appears for inputs that are ALMOST file-like.