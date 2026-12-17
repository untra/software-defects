def f():
    buf = bytearray(b'abc')
    with memoryview(buf) as mv:
        first = mv[0]
    return first
