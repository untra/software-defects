from . import mutated_state, unstructured_state, shared_state, common_defects, compound_defects
from .cwe import CWE_SHORT
from .narrative import CASCADE, TWO_HARD_PROBLEMS

DEFECTS = [
    mutated_state.FAMILY,
    unstructured_state.FAMILY,
    shared_state.FAMILY,
    common_defects.FAMILY,
    compound_defects.FAMILY,
]
