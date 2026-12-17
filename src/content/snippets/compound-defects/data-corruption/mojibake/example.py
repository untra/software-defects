# SMELL: write bytes in one charset, read them back assuming another.
# (file / network access x version / library mismanagement)
with open("names.csv", "w") as f:        # platform-default encoding (changed across versions)
    f.write(name)
...
name = open("names.csv", encoding="utf-8").read()   # decoded as UTF-8 -> mojibake
# every round-trip mangles the bytes further; the store is now corrupt.

# RIGHT: pin the encoding on both ends; never rely on the default.
with open("names.csv", "w", encoding="utf-8") as f:
    f.write(name)
name = open("names.csv", encoding="utf-8").read()