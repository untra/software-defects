from editor import valid_label
from importer import accepts_label

label = "x" * 32
print(valid_label(label), accepts_label(label))
