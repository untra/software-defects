def top_score(scores):
    scores.sort(reverse=True)
    return scores[0]


def report(scores):
    best = top_score(scores)
    return f"best {best}, first entry {scores[0]}"
