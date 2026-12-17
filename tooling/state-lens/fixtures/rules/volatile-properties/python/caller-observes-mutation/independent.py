def top_score(scores):
    scores.sort(reverse=True)
    return scores[0]


def report(scores):
    return f"best {top_score(scores)}"
