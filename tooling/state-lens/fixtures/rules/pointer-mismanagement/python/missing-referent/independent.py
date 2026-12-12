import weakref
class Row:
    pass
def f():
    cache = weakref.WeakValueDictionary()
    row = Row()
    other = Row()
    cache['k'] = row
    del other
    return cache.get('k')
