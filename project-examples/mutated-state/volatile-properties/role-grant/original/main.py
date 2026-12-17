from account import update_profile
from roles import can_delete

visitor = update_profile({"name": "guest"}, "editor")
print("guest can delete:", can_delete(visitor["role"]))
