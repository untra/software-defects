// SMELL: structural change during iteration -> exception
for (String s : list) {
    if (s.isBlank()) list.remove(s);   // ConcurrentModificationException
}

// RIGHT: removeIf, or an explicit Iterator.remove()
list.removeIf(String::isBlank);