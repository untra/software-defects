def reset_config():
    return {"retries": 3, "timeout": 10}


def main():
    config = {"retries": 0, "timeout": 60}
    config = reset_config()
    print(f"retries={config['retries']} timeout={config['timeout']}")


main()
