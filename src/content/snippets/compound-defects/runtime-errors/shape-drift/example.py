# SMELL: an attribute added only on one path; another path assumes it exists.
# (improper-initialization x duck-typing-without-contracts)
class Job:
    def __init__(self): self.status = "new"

def run(job):
    if job.status == "retry":
        job.result = recompute()     # 'result' set ONLY on the retry path
    report(job.result)               # AttributeError when status != "retry"

# RIGHT: give the shape a contract; every field exists from construction.
class Job:
    def __init__(self):
        self.status = "new"
        self.result = None           # always present