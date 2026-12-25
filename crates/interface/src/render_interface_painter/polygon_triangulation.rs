#[derive(Debug, Default)]
pub struct PolygonTriangulation {
    remaining: Vec<usize>,
    pub triangles: Vec<[usize; 3]>,
}

impl PolygonTriangulation {
    pub fn triangulate(&mut self, points: &[(f32, f32)]) {
        self.triangles.clear();
        self.remaining.clear();
        for (index, point) in points.iter().enumerate() {
            if self.remaining.last().is_none_or(|last| points[*last] != *point) {
                self.remaining.push(index);
            }
        }

        while self.remaining.len() > 1
            && self
                .remaining
                .first()
                .zip(self.remaining.last())
                .is_some_and(|(first, last)| points[*first] == points[*last])
        {
            self.remaining.pop();
        }

        if self.remaining.len() < 3 {
            return;
        }

        let area_sign = signed_area(points, &self.remaining).signum();
        if area_sign == 0.0 {
            return;
        }

        while self.remaining.len() > 3 {
            if !self.clip_one_ear(points, area_sign) {
                return;
            }
        }

        let [first, second, third] = [self.remaining[0], self.remaining[1], self.remaining[2]];

        if turn(points[first], points[second], points[third]) * area_sign > 0.0 {
            self.triangles.push([first, second, third]);
        }
    }

    fn clip_one_ear(&mut self, points: &[(f32, f32)], area_sign: f32) -> bool {
        let count = self.remaining.len();

        for position in 0..count {
            let previous = self.remaining[(position + count - 1) % count];
            let current = self.remaining[position];
            let next = self.remaining[(position + 1) % count];
            let corner_turn = turn(points[previous], points[current], points[next]) * area_sign;
            if corner_turn == 0.0 {
                self.remaining.remove(position);

                return true;
            }
            if corner_turn < 0.0 || self.any_point_inside(points, [previous, current, next], area_sign) {
                continue;
            }

            self.triangles.push([previous, current, next]);
            self.remaining.remove(position);

            return true;
        }

        false
    }

    fn any_point_inside(&self, points: &[(f32, f32)], corners: [usize; 3], area_sign: f32) -> bool {
        let [first, second, third] = corners.map(|corner| points[corner]);

        self.remaining.iter().filter(|index| !corners.contains(index)).any(|index| {
            let point = points[*index];

            turn(first, second, point) * area_sign >= 0.0
                && turn(second, third, point) * area_sign >= 0.0
                && turn(third, first, point) * area_sign >= 0.0
        })
    }
}

fn turn(from: (f32, f32), through: (f32, f32), to: (f32, f32)) -> f32 {
    (through.0 - from.0) * (to.1 - through.1) - (through.1 - from.1) * (to.0 - through.0)
}

fn signed_area(points: &[(f32, f32)], indices: &[usize]) -> f32 {
    let count = indices.len();

    (0..count)
        .map(|position| {
            let (x, y) = points[indices[position]];
            let (next_x, next_y) = points[indices[(position + 1) % count]];

            x * next_y - next_x * y
        })
        .sum::<f32>()
        * 0.5
}
