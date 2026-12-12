# SMELL: float money accrues rounding error
total = 0.1 + 0.2          # 0.30000000000000004

# RIGHT: Decimal keeps base-10 money exact
from decimal import Decimal
total = Decimal("0.1") + Decimal("0.2")   # Decimal('0.3')