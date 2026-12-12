def main():
    buf = bytearray(b"ada")
    with memoryview(buf) as view:
        snapshot = view.tobytes()
    buf.extend(b"ben")
    print(snapshot[0])


main()
