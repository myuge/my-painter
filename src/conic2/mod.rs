use cairo::Context;
use projgeom2d::*;

pub fn draw_contents(cr: &Context, width: i32, height: i32) {
    let zoom: f64 = 100.0;
    let disp: (f64, f64) = (40.0, -250.0);

    // Set the background color
    cr.set_source_rgb(0.0, 0.0, 0.5); // Indigo color
    cr.paint().expect("Failed to paint background");

    let range: projgeom2d::Range =
        projgeom2d::Range::new(&projgeom2d::Line::new(0.0, 1.0, 0.0), 0.1, 30000);

    let projection: Projectivity =
        Projectivity::new(-0.98, -2.0, 4.2, 11.115, -5.0, 7.2, 2.33, 1.0, 1.0);

    let mut points1 = Vec::<Option<super::Point>>::new();
    let mut points2 = Vec::<Option<super::Point>>::new();
    let mut lines = Vec::<super::Line>::new();
    for p in range.points {
        let p1 = Elem::Point(p);
        let p2 = projection.apply(&p1).to_point();
        let p1_zoomed = p.zoom(zoom).displacement(disp);
        let p2_zoomed = p2.zoom(zoom).displacement(disp);
        if projgeom2d::is_zero(p1_zoomed.z) {
            points1.push(None);
        } else {
            points1.push(Some(super::Point {
                x: p1_zoomed.x / p1_zoomed.z,
                y: p1_zoomed.y / p1_zoomed.z,
            }));
        }
        if projgeom2d::is_zero(p2_zoomed.z) {
            points2.push(None);
        } else {
            points2.push(Some(super::Point {
                x: p2_zoomed.x / p2_zoomed.z,
                y: p2_zoomed.y / p2_zoomed.z,
            }));
        }
        let l_proj = projgeom2d::join(&Elem::Point(p1_zoomed), &Elem::Point(p2_zoomed)).to_line();
        lines.push(super::Line {
            a: l_proj.a,
            b: l_proj.b,
            c: l_proj.c,
        });
    }

    cr.set_source_rgb(1.0, 1.0, 0.0); // Yellow color
    for l in lines {
        super::draw_line(cr, &l);
    }

    cr.set_source_rgb(0.0, 0.0, 1.0); // Blue color
    for p in points2 {
        match p {
            None => (),
            Some(p_euc) => super::draw_point(cr, &p_euc),
        }
    }

    cr.set_source_rgb(1.0, 0.0, 0.0); // Red color
    for p in points1 {
        match p {
            None => (),
            Some(p_euc) => super::draw_point(cr, &p_euc),
        }
    }
}
