mod conic1;
mod conic2;

use cairo::{Context, ImageSurface};
use gtk::glib::clone::Downgrade;
use gtk::glib::property::PropertyGet;
use gtk::{glib, Application, ApplicationWindow, Button, DrawingArea, Orientation, Viewport};
use gtk::{prelude::*, ScrolledWindow};
use image::{ImageBuffer, Rgba};
use std::env;

const APP_ID: &str = "com.example.MyPainter";

// euclidian 2D point
#[derive(Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, PartialEq)]
struct Line {
    a: f64,
    b: f64,
    c: f64,
}

struct Rgb {
    r: f64,
    g: f64,
    b: f64,
}

// const PAINTERS:[fn(Context,i32,i32);2] = [
//     conic1::draw_contents,
//     conic2::draw_contents,
// ];

const EPSILON: f64 = 1e-6;

// color index
const RED: usize = 0;
const ORANGE: usize = 1;
const YELLOW: usize = 2;
const GREEN: usize = 3;
const BLUE: usize = 4;
const INDIGO: usize = 5;
const PURPLE: usize = 6;

const COLORS: [Rgb; 7] = [
    // red
    Rgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    },
    // orange
    Rgb {
        r: 1.0,
        g: 0.5,
        b: 0.0,
    },
    // yellow
    Rgb {
        r: 1.0,
        g: 1.0,
        b: 0.0,
    },
    // green
    Rgb {
        r: 0.0,
        g: 0.5,
        b: 0.0,
    },
    // blue
    Rgb {
        r: 0.0,
        g: 0.0,
        b: 0.1,
    },
    // indigo
    Rgb {
        r: 0.0,
        g: 0.0,
        b: 0.5,
    },
    // purple
    Rgb {
        r: 0.5,
        g: 0.0,
        b: 0.5,
    },
];

const CANVAS_WIDTH: i32 = 1000;
const CANVAS_HEIGHT: i32 = 1000;
const X_MAX: f64 = (CANVAS_WIDTH as f64) / 2.0;
const Y_MAX: f64 = (CANVAS_HEIGHT as f64) / 2.0;

fn main() -> glib::ExitCode {
    // let args: Vec<String> = env::args().collect();

    // let arg1 = args.get(1);
    // let pixbuf = Pixbuf::from_file_at_scale("screenshot1.png", 552, 552, true)
    //     .expect("Failed to load image");
    // println!("Image loaded with dimensions: {}x{}", pixbuf.width(), pixbuf.height());
    // if let Some(image_filename) = arg1 {
    //     let options: &[(&str, &str)] = &[];
    //     let _ = pixbuf.savev(image_filename,"png", options);
    // }

    // Create a new application
    let app = Application::builder().application_id(APP_ID).build();

    // Connect to "activate" signal of `app`
    app.connect_activate(build_ui);

    // Run the application
    // app.run()
    // but to avoid the error:
    //   GLib-GIO-CRITICAL **: <timestamp>: This application can not open files.
    // following tweek is needed.
    let no_args: [&str; 0] = [];
    app.run_with_args(&no_args)
}

fn build_ui(app: &Application) {
    // Create a button with label and margins
    let button = Button::builder()
        .label("Save image")
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();

    // Connect to "clicked" signal of `button`
    button.connect_clicked(|_button| {
        save_to_png("output.png".to_string(), CANVAS_WIDTH, CANVAS_HEIGHT);
    });

    let scrolled_window = gtk::ScrolledWindow::builder()
        .min_content_width(CANVAS_WIDTH)
        .min_content_height(200)
        .build();
    scrolled_window.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    scrolled_window.set_propagate_natural_height(true);
    scrolled_window.set_propagate_natural_width(true);

    let canvas = DrawingArea::builder()
        .content_width(CANVAS_WIDTH)
        .content_height(CANVAS_HEIGHT)
        .can_focus(false)
        .build();

    canvas.set_draw_func(draw_contents);
    scrolled_window.set_child(Some(&canvas));

    canvas.connect_show(|_canvas| {
        //println!("canvas shown");
    });


    let vbox = gtk::Box::new(Orientation::Vertical, 0);

    vbox.append(&button);
    vbox.append(&scrolled_window);

    // Create a window and set the title
    let window = ApplicationWindow::builder()
        .application(app)
        .title("My Painter")
        .child(&vbox)
        .build();

    // Present window
    window.present();
}

fn draw_contents(_area: &DrawingArea, ctx: &Context, width: i32, height: i32) {
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, width, height)
       .expect("Can't create surface");
        ctx.set_source_surface(surface, 0.0, 0.0)
            .expect("failed to set source surface");

    // TODO: make this pluggable.
    //conic1::draw_contents(ctx, width, height);
    conic2::draw_contents(ctx, width, height);

    // any method to unset source surface.
    let dummy_surface =
        cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).expect("Can't create surface");
    ctx.set_source_surface(dummy_surface, 0.0, 0.0)
        .expect("failed to set source surface");
}

fn draw_point(cr: &Context, p: &Point) {
    let r = 5.0;
    let pex = p.x + X_MAX;
    let pey = -p.y + Y_MAX;
    cr.arc(pex as f64, pey as f64, r, 0.0, std::f64::consts::PI * 2.0);
    cr.fill().expect("Failed to fill circle");
}

fn draw_line(cr: &Context, l: &Line) {
    let ret = l.endpoints(X_MAX, Y_MAX);
    //println!("endpoints:{:?}", ret);
    match ret {
        None => return,
        Some((p1, p2)) => {
            let pe1x = p1.x + X_MAX;
            let pe1y = -p1.y + Y_MAX;
            let pe2x = p2.x + X_MAX;
            let pe2y = -p2.y + Y_MAX;
            cr.move_to(pe1x as f64, pe1y as f64);
            cr.line_to(pe2x as f64, pe2y as f64);
            cr.stroke().expect("Failed to stroke line");
        }
    }
}

// it'll better to use image_surface used in drawing_area for save image to file.
// because my_draw_content function needs to be called only once.
// But it seems difficult. image_surface is referenced in cairo context
// and surface.data is not accessible from outside of the context.

// an implementation of image_surface_data to png file. simple than imagined.
fn save_to_png(filename: String, width: i32, height: i32) {
    //fn save_to_png(surface: &mut ImageSurface, filename: String, width: i32, height: i32) {
    let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, width, height)
        .expect("Can't create surface");

    let ctx = cairo::Context::new(&surface).expect("Can't create context");

    // TODO: make this pluggable.
    //conic1::draw_contents(&ctx, width, height);
    conic2::draw_contents(&ctx, width, height);

    surface.flush();

    // if ctx is not dropped, panic occurs
    // at surface.data() because of ctx borrows data.
    drop(ctx);

    let stride: i32;
    {
        // to avoid mutable/nonmutable imcompatibility
        stride = surface.stride();
    }
    let data: cairo::ImageSurfaceData<'_> = surface.data().unwrap();
    //println!("stride: {}", stride);
    //println!("data : {}", data.as_bytes()[0..56].iter().map(|b| format!("{:02X}", b)).collect::<Vec<String>>().join(" "));

    let mut buf: Box<[u8]> = Box::new([0; (CANVAS_WIDTH as usize) * (CANVAS_HEIGHT as usize) * 4]);

    argb_to_rgba(
        &data,
        &mut buf,
        width as usize,
        height as usize,
        stride as usize,
    );

    //println!("buf  : {}", buf[0..56].iter().map(|b| format!("{:02X}", b)).collect::<Vec<String>>().join(" "));

    // following are output of copilot
    let image_buffer: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(width as u32, height as u32, buf.to_vec())
            .expect("Failed to create ImageBuffer");

    image_buffer.save(filename).expect("Failed to save image");
}

// mostly output of copilot
// converts ARGB (cairo) to RGBA (image crate)
fn argb_to_rgba(src: &[u8], dst: &mut [u8], width: usize, height: usize, stride: usize) {
    for y in 0..height {
        for x in 0..width {
            let src_index = y * stride + x * 4;
            let dst_index = (y * width + x) * 4;

            // byte order is BGRA on this machine (little endian)
            let b = src[src_index];
            let g = src[src_index + 1];
            let r = src[src_index + 2];
            let a = src[src_index + 3];

            dst[dst_index] = r;
            dst[dst_index + 1] = g;
            dst[dst_index + 2] = b;
            dst[dst_index + 3] = a;
        }
    }
}

// get crossing points with rectangle(-x_limit, -y_limit),(x_limit,y_limit)
// euclidize.
impl Line {
    pub fn endpoints(&self, x_limit: f64, y_limit: f64) -> Option<(Point, Point)> {
        let mut p1: Point = Point { x: 0.0, y: 0.0 };
        let mut p1_found = false;
        let line_plus_x = Line {
            a: 1.0,
            b: 0.0,
            c: -x_limit,
        };
        let line_minus_x = Line {
            a: 1.0,
            b: 0.0,
            c: x_limit,
        };
        let line_plus_y = Line {
            a: 0.0,
            b: 1.0,
            c: -y_limit,
        };
        let line_minus_y = Line {
            a: 0.0,
            b: 1.0,
            c: y_limit,
        };
        // check intersection with plus-x-limit
        let ret = self.meet(&line_plus_x);
        match ret {
            None => {
                // self is parallel with y-axis
                let x = -self.c / self.a;
                p1 = Point { x: x, y: y_limit };
                let p2 = Point { x: x, y: -y_limit };
                return Some((p1, p2));
            }
            Some(px_plus) => {
                // has crossing-point with pus-x-limit line.
                let y_tmp = px_plus.y;
                if y_tmp.abs() <= y_limit {
                    p1 = Point {
                        x: x_limit,
                        y: y_tmp,
                    };
                    p1_found = true;
                }
            }
        }
        // check intersection with minus-x-limit
        let px_minus = self.meet(&line_minus_x).unwrap();
        //println!("px_minus:{:?}", px_minus);
        // self is non-parallel with y-axis.
        let y_tmp = px_minus.y;
        if y_tmp.abs() <= y_limit {
            let ptmp = Point {
                x: -x_limit,
                y: y_tmp,
            };
            if p1_found {
                return Some((p1, ptmp));
            } else {
                p1 = ptmp;
                p1_found = true;
            }
        }
        // check intersection with plus-y-limit
        let ret = self.meet(&line_plus_y);
        //println!("py_plus:{:?}", py_plus);
        match ret {
            None => {
                // parallel with x-axis
                let y = -self.c / self.b;
                p1 = Point { x: x_limit, y };
                let p2 = Point { x: -x_limit, y };
                return Some((p1, p2));
            }
            Some(py_plus) => {
                let x_tmp = py_plus.x;
                if x_tmp.abs() <= x_limit {
                    let ptmp = Point {
                        x: x_tmp,
                        y: y_limit,
                    };
                    if p1_found {
                        return Some((p1, ptmp));
                    } else {
                        p1 = ptmp;
                        p1_found = true;
                    }
                }
            }
        }
        // check intersection with minus-y-limit
        let py_minus = self.meet(&line_minus_y).unwrap();
        //println!("py_minus:{:?}", py_minus);
        // self is non-parallel with x-axis.
        let x_tmp = py_minus.x;
        if x_tmp.abs() <= x_limit {
            let ptmp = Point {
                x: x_tmp,
                y: -y_limit,
            };
            if p1_found {
                return Some((p1, ptmp));
            }
        }
        None
    }

    fn meet(&self, l: &Line) -> Option<Point> {
        let xtmp = self.b * l.c - l.b * self.c;
        let ytmp = self.c * l.a - l.c * self.a;
        let ztmp = self.a * l.b - l.a * self.b;
        if is_zero(ztmp) {
            None
        } else {
            Some(Point {
                x: xtmp / ztmp,
                y: ytmp / ztmp,
            })
        }
    }
}

pub fn is_zero(x: f64) -> bool {
    x.abs() < EPSILON
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_endpoints() {
        let l = Line {
            a: 1.0,
            b: -1.0,
            c: 0.0,
        };
        let res = l.endpoints(500.0, 500.0).unwrap();
        assert_eq!(res.0, Point { x: 500.0, y: 500.0 });
        assert_eq!(
            res.1,
            Point {
                x: -500.0,
                y: -500.0,
            }
        );
        let l2 = Line {
            a: 1.0,
            b: -1.0,
            c: 250.0,
        };
        let res2 = l2.endpoints(500.0, 500.0).unwrap();
        assert_eq!(
            res2.0,
            Point {
                x: -500.0,
                y: -250.0,
            }
        );
        assert_eq!(res2.1, Point { x: 250.0, y: 500.0 });
    }
}
