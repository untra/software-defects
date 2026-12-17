import requests


def offline_session():
    import requests_mock as mocks

    session = requests.Session()
    adapter = mocks.Adapter()
    session.mount("mock://", adapter)
    return session
