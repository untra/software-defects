import weakref
class Row:
    pass
def f():
    cache = weakref.WeakValueDictionary()
    row = Row()
    cache['k'] = row
    val = cache.get('k')
    del row
    return val
