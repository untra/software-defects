# SMELL: materialize everything in RAM -> the OOM killer wins
rows = [transform(r) for r in db.fetch_all()]   # 50M rows at once
return summarize(rows)

# RIGHT: stream and process in bounded chunks
total = Summary()
for batch in db.iter_batches(size=10_000):
    total.update(transform(r) for r in batch)
return total