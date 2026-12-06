# SMELL: store unvalidated input, then trust it on the way back out.
# (file / network access x lack of input validation)
db.execute("INSERT INTO notes(body) VALUES (?)", [body])   # raw user HTML stored
...
page += row["body"]            # later rendered to every viewer -> stored XSS
# or: db.execute("... WHERE name = '" + row["name"] + "'")  # second-order SQLi

# RIGHT: validate on the way in, encode on the way out, parameterize always.
db.execute("INSERT INTO notes(body) VALUES (?)", [clean(body)])
page += escape_html(row["body"])