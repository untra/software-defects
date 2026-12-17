def rank(scores):
    scores.sort(reverse=True)


def report(scores):
    rank(scores)
    return f"first entry {scores[0]}"
