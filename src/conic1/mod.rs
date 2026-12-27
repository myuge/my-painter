use cairo::Context;
use projgeom2d::*;

pub fn draw_contents(cr: &Context, width: i32, height: i32) {
    let zoom: f64 = 100.0;
    let disp: (f64, f64) = (-160.0, -120.0);

    // Set the background color
    cr.set_source_rgb(0.0, 0.0, 0.5); // Indigo color
    //cr.set_source_rgb(1.0, 1.0, 0.0); // yellow
    cr.paint().expect("Failed to paint background");

    //let pencil: Pencil = Pencil::new(&projgeom2d::Point::new(0.0, 0.0, 1.0), 100);
    let pencil: Pencil = Pencil::new(&projgeom2d::Point::new(0.0, 0.0, 1.0), 200);

    let projection: Projectivity =
	//Projectivity::new(-0.98, -2.0, 4.2, 11.115, -5.0, 7.2, 2.33, 1.0);
	// oval:
	// Projectivity::new(1.0,
	// 		  1.0,
	// 		  29019977.0/9103600.0,
	// 		  (46595398.0-89995293.0)/58039954.0,
	// 		  (93190796.0-66437659.0)/116079908.0,
	// 		  23297699.0/9103600.0,
	// 		  (-(4551800.0*(46595398.0-89995293.0)/29019977.0)-4365590.0)/23297699.0,
	// 		  -(9103600.0+9320845.0)/29019977.0);
	// hypabola:
	Projectivity::new(1.0,
			  1.0,
			  29019977.0/9103600.0,
			  (46595398.0-89995293.0)/58039954.0,
			  (93190796.0-66437659.0)/116079908.0,
			  23297699.0/9103600.0,
			  (-(4551800.0*(46595398.0-89995293.0)/29019977.0)-4365590.0)/23297699.0,
			  (9103600.0+9320845.0)/29019977.0,
			  1.0);

    let mut lines1 = Vec::<super::Line>::new();
    let mut lines2 = Vec::<super::Line>::new();
    let mut points = Vec::<Option<super::Point>>::new();
    for l in pencil.lines {
        let l1 = Elem::Line(l);
        let l2 = projection.apply(&l1).to_line();
        let l1_zoomed = l.zoom(zoom).displacement(disp);
        let l2_zoomed = l2.zoom(zoom).displacement(disp);
        let l1_euc = super::Line {
            a: l1_zoomed.a,
            b: l1_zoomed.b,
            c: l1_zoomed.c,
        };
        lines1.push(l1_euc);
        let l2_euc = super::Line {
            a: l2_zoomed.a,
            b: l2_zoomed.b,
            c: l2_zoomed.c,
        };
        lines2.push(l2_euc);
        let p_proj = projgeom2d::meet(&Elem::Line(l1_zoomed), &Elem::Line(l2_zoomed)).to_point();
        if projgeom2d::is_zero(p_proj.z) {
            points.push(None);
        } else {
            points.push(Some(super::Point {
                x: p_proj.x / p_proj.z,
                y: p_proj.y / p_proj.z,
            }));
        }
    }

    cr.set_source_rgb(0.0, 0.0, 1.0); // Blue color
    for l in lines2 {
        super::draw_line(cr, &l);
    }

    cr.set_source_rgb(1.0, 0.0, 0.0); // Red color
    for l in lines1 {
        super::draw_line(cr, &l);
    }

    cr.set_source_rgb(1.0, 1.0, 0.0); // Yellow color
    //cr.set_source_rgb(0.0, 0.0, 0.5); // indigo
    for p in points {
        match p {
            None => (),
            Some(p_euc) => super::draw_point(cr, &p_euc),
        }
    }
}
