from freezegun import freeze_time

from billing.clock import now


@freeze_time("2024-01-01")
def test_now_is_frozen():
    assert now().year == 2024
