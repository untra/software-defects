import weakref
class Row:
    pass
def f():
    cache = weakref.WeakValueDictionary()
    row = Row()
    cache['a'] = row
    del row
    return cache.get('b')
