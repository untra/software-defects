# SMELL: a secret committed in source -- SAST and secret scanners flag this
API_KEY = "sk_live_51H8xQ2eZvKf9pQ"      # now in git history forever

# RIGHT: read from the environment / a secret manager
API_KEY = os.environ["API_KEY"]