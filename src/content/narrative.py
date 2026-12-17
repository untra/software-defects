CASCADE = {
    "intro": "A code smell is not the bug. It is the smell of one nearby.",
    "stages": [
        {"label": "Code Smell", "note": "A pattern that hints at a structural problem. Rotting code does not cause smells \u2014 code causes smells."},
        {"label": "Software Defect", "note": "The latent fault the smell was pointing at. It may pass every test and still be there."},
        {"label": "Vulnerability", "note": "What the defect becomes once it ships and meets the real world."},
    ],
    # software defects suggest vulnerabilities (slide 3)
    "exploits": [
        {"defect": "Software that crashes", "becomes": "a Denial-of-Service attack"},
        {"defect": "Edge cases & complexity", "becomes": "an Abuse of Terms"},
        {"defect": "Race conditions & lag", "becomes": "a way to cheat and scam"},
    ],
    "kicker": "This is why we can't have nice things.",
}

# The recurring joke that shows up across three of the four decks.
TWO_HARD_PROBLEMS = [
    "naming things",
    "off-by-one errors",
    "cache invalidation",
]
