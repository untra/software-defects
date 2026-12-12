// STATEFUL TOOL: a `var` index over an inclusive range
var i = 0
while (i <= list.size) {       // <= visits the invalid index size
    println(list[i])           // IndexOutOfBoundsException
    i += 1
}

// RIGHT: `until` is half-open; no var to mismanage
for (x in list) println(x)