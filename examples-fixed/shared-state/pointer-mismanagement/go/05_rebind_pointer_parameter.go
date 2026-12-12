package main

import "fmt"

type Config struct {
	Host string
	Port int
}

func resetConfig() *Config {
	return &Config{Host: "localhost", Port: 8080}
}

func main() {
	cfg := &Config{Host: "legacy.internal", Port: 9000}
	cfg = resetConfig()
	fmt.Printf("%s:%d\n", cfg.Host, cfg.Port)
}
