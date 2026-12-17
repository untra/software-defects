def f():
    buf = bytearray(b'abc')
    mv = memoryview(buf)
    mv.release()
    buf.extend(b'd')
    return len(buf)
