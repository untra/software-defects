# V = I * R  ->  I = V / R
def current(voltage, resistance):
    return voltage / resistance        # boom when resistance == 0

# RIGHT: make the impossible value unrepresentable
def current(voltage, resistance):
    if resistance == 0:
        raise ValueError("resistance must be non-zero")
    return voltage / resistance