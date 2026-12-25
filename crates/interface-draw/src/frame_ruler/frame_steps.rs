const PREFERRED_DIVISORS: [i64; 3] = [2, 3, 5];
const LARGEST_STEP_FRAMES: i64 = 1 << 30;

fn divisor_of(distance: i64) -> i64 {
    let mut first_clean = None;

    for divisor in PREFERRED_DIVISORS {
        let quotient = distance / divisor;
        let divides_cleanly = quotient * divisor == distance;
        if divides_cleanly && quotient == 2 {
            return divisor;
        }
        if divides_cleanly && first_clean.is_none() {
            first_clean = Some(divisor);
        }
    }

    first_clean.unwrap_or(distance)
}

pub fn major_step_frames(base_frames: i64, points_per_frame: f32, smallest_gap_points: f32) -> i64 {
    if points_per_frame <= 0.0 || !points_per_frame.is_finite() {
        return 1;
    }

    let mut distance = base_frames.max(1);

    if points_per_frame * distance as f32 > smallest_gap_points {
        while distance > 1 {
            let smaller = distance / divisor_of(distance);
            if points_per_frame * (smaller as f32) < smallest_gap_points {
                break;
            }

            distance = smaller;
        }
    } else {
        while points_per_frame * (distance as f32) < smallest_gap_points && distance < LARGEST_STEP_FRAMES {
            distance *= 2;
        }
    }

    distance
}

pub fn minor_step_frames(major_step: i64) -> Option<i64> {
    if major_step <= 1 {
        return None;
    }

    Some(major_step / divisor_of(major_step))
}
