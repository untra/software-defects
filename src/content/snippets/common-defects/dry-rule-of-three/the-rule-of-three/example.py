# 1st time: just write it.
price_a = qty_a * unit_a * (1 - discount_a)
# 2nd time: a coincidence -- resist abstracting yet.
price_b = qty_b * unit_b * (1 - discount_b)
# 3rd time: NOW extract -- the pattern is proven.
def line_total(qty, unit, discount):
    return qty * unit * (1 - discount)