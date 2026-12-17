import requests


def invoice(session: requests.Session, number):
    return session.get(f"/invoices/{number}").json()
