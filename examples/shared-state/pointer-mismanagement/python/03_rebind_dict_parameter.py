def reset_config(config):
    config = {"retries": 3, "timeout": 10}


def main():
    config = {"retries": 0, "timeout": 60}
    reset_config(config)
    print(f"retries={config['retries']} timeout={config['timeout']}")


main()
