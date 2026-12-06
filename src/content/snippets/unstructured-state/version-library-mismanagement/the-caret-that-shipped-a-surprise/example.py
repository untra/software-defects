# requirements.txt -- WRONG: unpinned, resolves differently over time
requests
urllib3

# RIGHT: pin exact versions for reproducible installs
requests==2.31.0
urllib3==2.2.1