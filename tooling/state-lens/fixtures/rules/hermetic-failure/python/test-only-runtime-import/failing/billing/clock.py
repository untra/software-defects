from freezegun import freeze_time


def frozen(instant):
    return freeze_time(instant)
