# nil quietly threads through everything
user = {name: "Pam"}
user[:age] + 1        # NoMethodError: undefined `+' for nil

# RIGHT: fetch with a default, or fail loudly on purpose
age = user.fetch(:age, 0)
age = user.fetch(:age) { raise "age is required" }