# Python has no ++ on purpose -- the antidote by design
i = 0
# i++            # SyntaxError

i += 1            # one explicit, atomic step

# +1 in a comprehension stays a value, never a hidden write
nums = [n + 1 for n in range(4)]   # [1, 2, 3, 4]