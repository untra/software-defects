# SMELL: cooperative methods clobber unless each calls super()
class A:        # mixin
    def setup(self): self.log = ["A"]
class B:        # mixin
    def setup(self): self.log = ["B"]
class W(A, B):  # MRO is A, B -- B.setup never runs
    pass
W().setup()              # log == ['A']

# RIGHT: cooperate via super() so every mixin contributes
class A:
    def setup(self): super().setup(); self.log.append("A")