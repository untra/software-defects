# SMELL: unhandled parse + unbounded work takes the worker down
@app.post("/calc")
def calc():
    n = int(request.form["n"])     # "abc" -> ValueError -> 500, repeatable
    return str(fib(n))             # n = 10_000_000 -> CPU exhaustion

# RIGHT: validate and bound before doing work
n = request.form.get("n", "")
if not n.isdigit() or int(n) > 1000:
    abort(400)