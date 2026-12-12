# SMELL: trust a third party's shape; mutate local state from it.
# (impure-functions / external read x lack-of-input-validation)
resp = requests.get(url).json()      # third party, shape not guaranteed
user.age = resp["profile"]["age"]    # KeyError the day they rename a field
                                     # -- first seen live, in the demo

# RIGHT: validate at the boundary; fail with a clear, handled error.
data = UserSchema.parse(resp)        # parse, don't trust
user.age = data.profile.age