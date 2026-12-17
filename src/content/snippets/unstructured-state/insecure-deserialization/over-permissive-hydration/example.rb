# WRONG: mass assignment trusts every key in the payload
user = User.new(params)         # params has admin: true -> privilege escalation
user.save

# RIGHT: strong params -- an explicit allowlist of fields
permitted = params.require(:user).permit(:name, :email)
user = User.new(permitted)      # admin can't be set from input