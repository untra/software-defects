# STATEFUL TOOL: a hand-mutated counter and a fixed bound drift apart
i = 0
total = 0
while i <= len(nums):        # <= runs one extra iteration
    total += nums[i]         # IndexError on the last pass
    i += 1

# RIGHT: iterate the object; no counter to mutate
total = sum(nums)