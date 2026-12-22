//! Native Win32 + Direct2D preview renderer.
//! This milestone intentionally opens as a normal, non-topmost window.
//! Desktop-host attachment is kept separate until it can be tested safely.
use std::{cell::RefCell, error::Error, f32::consts::TAU, time::Instant};
use windows_numerics::Vector2;
use windows::{
    core::{w, Result as WinResult},
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Direct2D::{
            Common::D2D1_COLOR_F,
            D2D1CreateFactory, D2D1_FACTORY_TYPE_SINGLE_THREADED,
            D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE,
            D2D1_RENDER_TARGET_PROPERTIES, ID2D1Factory, ID2D1HwndRenderTarget,
            ID2D1SolidColorBrush,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            BeginPaint, CreateWindowExW, DefWindowProcW, DispatchMessageW, EndPaint,
            GetMessageW, InvalidateRect, LoadCursorW, PostQuitMessage, RegisterClassW,
            SetTimer, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT,
            IDC_ARROW, MSG, PAINTSTRUCT, SW_SHOW, WM_DESTROY, WM_PAINT, WM_TIMER,
            WNDCLASSW, WS_CAPTION, WS_OVERLAPPED, WS_SYSMENU, WS_MINIMIZEBOX,
        },
    },
};

thread_local! {
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let module = unsafe { GetModuleHandleW(None)? };
    let instance = HINSTANCE(module.0);
    let class_name = w!("LumaNativeWindow");
    let class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        lpszClassName: class_name,
        ..Default::default()
    };
    let atom = unsafe { RegisterClassW(&class) };
    if atom == 0 {
        return Err(std::io::Error::last_os_error().into());
    }

    // A normal window for the first renderer milestone: never topmost and
    // never attached to the taskbar or Explorer desktop host yet.
    let hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            class_name,
            w!("Luma — Liquid Glass Visualizer Preview"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT, CW_USEDEFAULT, 560, 620,
            HWND::default(), None, instance, None,
        )
    };
    if hwnd.0.is_null() {
        return Err(std::io::Error::last_os_error().into());
    }

    let renderer = Renderer::new(hwnd)?;
    RENDERER.with(|slot| *slot.borrow_mut() = Some(renderer));
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        // Idle animation is deliberately capped at 8 FPS.
        SetTimer(hwnd, 1, 125, None);
    }

    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) }.as_bool() {
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

unsafe extern "system" fn window_proc(
    hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            unsafe { BeginPaint(hwnd, &mut paint) };
            RENDERER.with(|slot| {
                if let Some(renderer) = slot.borrow_mut().as_mut() {
                    renderer.draw();
                }
            });
            unsafe { EndPaint(hwnd, &paint) };
            LRESULT(0)
        }
        WM_TIMER => {
            unsafe { InvalidateRect(hwnd, None, false) };
            LRESULT(0)
        }
        WM_DESTROY => {
            RENDERER.with(|slot| *slot.borrow_mut() = None);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

struct Renderer {
    target: ID2D1HwndRenderTarget,
    glass: ID2D1SolidColorBrush,
    glass_edge: ID2D1SolidColorBrush,
    cyan: ID2D1SolidColorBrush,
    violet: ID2D1SolidColorBrush,
    white: ID2D1SolidColorBrush,
    started: Instant,
}

impl Renderer {
    fn new(hwnd: HWND) -> WinResult<Self> {
        let factory: ID2D1Factory = unsafe {
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?
        };
        let target_size = windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U {
            width: 560,
            height: 620,
        };
        let hwnd_properties = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: target_size,
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let target = unsafe {
            factory.CreateHwndRenderTarget(
                &D2D1_RENDER_TARGET_PROPERTIES::default(),
                &hwnd_properties,
            )?
        };
        let make_brush = |r, g, b, a| unsafe {
            target.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None)
        };
        Ok(Self {
            target,
            glass: make_brush(0.035, 0.075, 0.12, 0.88)?,
            glass_edge: make_brush(0.55, 0.82, 0.95, 0.30)?,
            cyan: make_brush(0.20, 0.82, 1.0, 0.92)?,
            violet: make_brush(0.66, 0.52, 1.0, 0.90)?,
            white: make_brush(0.88, 0.94, 1.0, 0.92)?,
            started: Instant::now(),
        })
    }

    fn draw(&mut self) {
        let elapsed = self.started.elapsed().as_secs_f32();
        let pulse = 0.5 + 0.5 * (elapsed * 0.75).sin();
        let size = self.target.GetSize();
        let centre = Vector2::new(size.width * 0.5, size.height * 0.43);

        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&D2D_COLOR_F { r: 0.012, g: 0.025, b: 0.045, a: 1.0 }));

            // Frosted-glass card and a fine luminous edge.
            let panel = windows::Win32::Graphics::Direct2D::Common::D2D1_ROUNDED_RECT {
                rect: windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F {
                    left: 22.0, top: 22.0, right: size.width - 22.0, bottom: size.height - 22.0,
                },
                radiusX: 28.0, radiusY: 28.0,
            };
            self.target.FillRoundedRectangle(&panel, &self.glass);
            self.target.DrawRoundedRectangle(&panel, &self.glass_edge, 1.0, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);

            // Bass halo placeholder: the live WASAPI stream will drive this
            // intensity once the capture worker is connected.
            let halo_radius = 94.0 + pulse * 8.0;
            let halo = ellipse(centre.x, centre.y, halo_radius, halo_radius);
            self.target.DrawEllipse(&halo, &self.violet, 2.0 + pulse * 3.0, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);

            // Circular radial bars; every bar begins outside the cover gap.
            for index in 0..64 {
                let angle = index as f32 * TAU / 64.0 - std::f32::consts::FRAC_PI_2;
                let wave = (0.5 + 0.5 * (elapsed * 0.9 + index as f32 * 0.31).sin());
                let ambient_length = 5.0 + wave * (5.0 + pulse * 7.0);
                let inner = 112.0;
                let outer = inner + ambient_length;
                let start = Vector2::new(centre.x + angle.cos() * inner, centre.y + angle.sin() * inner);
                let end = Vector2::new(centre.x + angle.cos() * outer, centre.y + angle.sin() * outer);
                let brush = if index % 2 == 0 { &self.cyan } else { &self.violet };
                self.target.DrawLine(start, end, brush, 2.6, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);
            }

            // Centre disc is the reserved circular album-art viewport.
            // GSMTC thumbnail decoding and circular bitmap clipping follow next.
            let cover_shadow = ellipse(centre.x, centre.y, 76.0, 76.0);
            self.target.FillEllipse(&cover_shadow, &self.glass_edge);
            let cover = ellipse(centre.x, centre.y, 72.0, 72.0);
            self.target.FillEllipse(&cover, &self.glass);
            let inner_ring = ellipse(centre.x, centre.y, 67.0, 67.0);
            self.target.DrawEllipse(&inner_ring, &self.white, 1.0, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);

            // Minimal Luma mark.
            let mark_top = Vector2::new(centre.x - 10.0, centre.y - 22.0);
            let mark_bottom = Vector2::new(centre.x - 10.0, centre.y + 20.0);
            let mark_end = Vector2::new(centre.x + 16.0, centre.y + 20.0);
            self.target.DrawLine(mark_top, mark_bottom, &self.cyan, 5.0, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);
            self.target.DrawLine(mark_bottom, mark_end, &self.cyan, 5.0, None::<&windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle>);

            // Discreet glass status capsule.
            let capsule = windows::Win32::Graphics::Direct2D::Common::D2D1_ROUNDED_RECT {
                rect: windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F {
                    left: 155.0, top: size.height - 112.0, right: size.width - 155.0, bottom: size.height - 76.0,
                },
                radiusX: 18.0, radiusY: 18.0,
            };
            self.target.FillRoundedRectangle(&capsule, &self.glass_edge);
            self.target.EndDraw(None, None).ok();
        }
    }
}

fn ellipse(x: f32, y: f32, radius_x: f32, radius_y: f32)
    -> windows::Win32::Graphics::Direct2D::Common::D2D1_ELLIPSE
{
    windows::Win32::Graphics::Direct2D::Common::D2D1_ELLIPSE {
        point: windows::Win32::Graphics::Direct2D::Common::D2D_POINT_2F { x, y },
        radiusX: radius_x,
        radiusY: radius_y,
    }
}
