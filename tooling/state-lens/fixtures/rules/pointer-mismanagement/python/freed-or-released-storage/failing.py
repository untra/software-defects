def f():
    buf = bytearray(b'abc')
    with memoryview(buf) as mv:
        saved = mv
    return saved[0]
