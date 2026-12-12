pub fn region() -> String {
    std::env::var("DEPLOY_REGION").unwrap_or_else(|_| "us-east-1".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "integration: reads the deployment environment"]
    fn region_matches_deployment() {
        assert_eq!(region(), "eu-west-1");
    }
}
