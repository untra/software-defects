def average(scores):
    return sum(scores) / len(scores)   # ZeroDivisionError on []

# RIGHT: define the empty case before you divide
def average(scores):
    if not scores:
        return None                    # or 0.0, but say so on purpose
    return sum(scores) / len(scores)