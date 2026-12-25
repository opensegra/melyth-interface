pub fn stepped_tab(index: i64, count: i64, direction: i64, wraps: bool) -> i64 {
    if count <= 0 {
        return index;
    }

    let next = index + direction.signum();

    if wraps { next.rem_euclid(count) } else { next.clamp(0, count - 1) }
}
