fn main() {
    let v = vec![10u64, 20];
    let mut other = vec![1u64];
    let p: *const u64 = &v[0];
    other.push(2);
    let _ = unsafe { *p };
}
