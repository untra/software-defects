# WRONG: trust the inbound dict's keys and types
def handle(payload):
    return charge(payload["amount"] * 100)   # KeyError / TypeError roulette

# RIGHT: validate into a typed model at the edge (pydantic)
class Order(BaseModel):
    amount: condecimal(gt=0)

def handle(payload):
    order = Order(**payload)        # raises ValidationError on bad input
    return charge(order.amount * 100)