// These LOOK identical, but encode two different policies:
const taxRate = (amt) => amt * 0.0825;   // sales tax (law)
const tipRate = (amt) => amt * 0.0825;   // suggested tip (today)

// WRONG-DRY: merge them and they change together by accident
const rate = (amt) => amt * 0.0825;      // now tip can never differ from tax

// RIGHT: same value, different KNOWLEDGE -- keep them apart
const SALES_TAX = 0.0825, DEFAULT_TIP = 0.0825;