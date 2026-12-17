package config

import (
	"os"
	"testing"
)

func Region() string {
	if region := os.Getenv("DEPLOY_REGION"); region != "" {
		return region
	}
	return "us-east-1"
}

func TestRegionFromEnvironment(t *testing.T) {
	t.Setenv("DEPLOY_REGION", "eu-west-1")
	if got := Region(); got != "eu-west-1" {
		t.Fatalf("Region() = %q", got)
	}
}
