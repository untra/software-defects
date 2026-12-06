# SMELL: a storage bucket left open to the world
resource "aws_s3_bucket_acl" "data" {
  acl = "public-read"           # anyone can list and read objects
}

# RIGHT: private by default; grant access explicitly
resource "aws_s3_bucket_acl" "data" {
  acl = "private"
}