def top_score(scores):
    ordered = sorted(scores, reverse=True)
    return ordered[0]


def report(scores):
    best = top_score(scores)
    return f"best {best}, first entry {scores[0]}"
