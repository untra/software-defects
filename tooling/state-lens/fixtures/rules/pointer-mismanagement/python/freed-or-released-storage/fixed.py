def f():
    buf = bytearray(b'abc')
    with memoryview(buf) as mv:
        saved = mv.tobytes()
    return saved[0]
