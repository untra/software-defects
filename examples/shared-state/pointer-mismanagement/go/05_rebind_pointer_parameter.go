package main

import "fmt"

type Config struct {
	Host string
	Port int
}

func resetConfig(cfg *Config) {
	cfg = &Config{Host: "localhost", Port: 8080}
	_ = cfg
}

func main() {
	cfg := &Config{Host: "legacy.internal", Port: 9000}
	resetConfig(cfg)
	fmt.Printf("%s:%d\n", cfg.Host, cfg.Port)
}
