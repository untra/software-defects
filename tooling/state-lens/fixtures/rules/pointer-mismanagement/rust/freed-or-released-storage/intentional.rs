fn main() {
    let v = vec![10u64, 20];
    let p: *const u64 = &v[0];
    let _ = unsafe { *p };
}
