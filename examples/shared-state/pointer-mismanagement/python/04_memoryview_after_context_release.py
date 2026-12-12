def main():
    buf = bytearray(b"hello")
    with memoryview(buf) as view:
        saved = view
    print(saved[0])


main()
