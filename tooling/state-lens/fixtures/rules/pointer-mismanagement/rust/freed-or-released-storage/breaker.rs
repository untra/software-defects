fn main() {
    let mut v = vec![10u64, 20];
    let p: *const u64 = &v[0];
    let _ = unsafe { *p };
    v.push(30);
}
