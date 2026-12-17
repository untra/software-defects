import weakref
class Row:
    pass
def f():
    cache = weakref.WeakValueDictionary()
    row = Row()
    cache['k'] = row
    kept = [row]
    del row
    return cache.get('k'), kept
