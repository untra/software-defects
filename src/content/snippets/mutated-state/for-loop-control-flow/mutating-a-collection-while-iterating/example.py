# SMELL: deleting while iterating shifts items under the cursor
nums = [1, 2, 2, 3]
for n in nums:
    if n == 2:
        nums.remove(n)      # skips the second 2
# nums -> [1, 2, 3]

# RIGHT: build a new list; never mutate what you iterate
nums = [n for n in nums if n != 2]   # [1, 3]