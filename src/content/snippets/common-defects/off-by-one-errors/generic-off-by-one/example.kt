// WRONG: 0..size is inclusive of size
for (i in 0..list.size) print(list[i])   // IndexOutOfBounds on size

// RIGHT: 0 until size is half-open
for (i in 0 until list.size) print(list[i])