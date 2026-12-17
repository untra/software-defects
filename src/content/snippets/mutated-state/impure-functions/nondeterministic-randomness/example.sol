// ENTROPY in the worst place: a smart contract.
// SMELL: block values are attacker-influenced "randomness"
function badRandom() public view returns (uint) {
    return uint(keccak256(abi.encode(block.timestamp))) % 100;
}

// RIGHT: use a verifiable random function (Chainlink VRF)
// instead of block.timestamp / blockhash.