use crate::config::{AppBackground, AppLanguage, Rgba};
use crate::render::layout::Rect;
use std::collections::HashMap;
use std::path::Path;
use windows::core::{w, Interface, Result, HSTRING};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{GENERIC_WRITE, HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
    D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Bitmap1, ID2D1Brush, ID2D1Device, ID2D1DeviceContext,
    ID2D1Factory, ID2D1Factory1, ID2D1Geometry, ID2D1LinearGradientBrush, ID2D1PathGeometry,
    ID2D1RadialGradientBrush, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES, D2D1_BITMAP_PROPERTIES1,
    D2D1_BRUSH_PROPERTIES, D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_CUSTOM,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_LAYER_OPTIONS1_NONE,
    D2D1_LAYER_PARAMETERS1, D2D1_LINE_JOIN_ROUND, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1,
    D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE,
    D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, IDWriteTextLayout,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapEncoderNoCache, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

const EMBEDDED_CAT_WALLPAPER: &[u8] = include_bytes!("../../assets/cat-wallpaper.jpg");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextStyleKey {
    pub size_x10: u16,
    pub weight: u16,
    pub align: u8, // 0=left, 1=center, 2=right
    pub wrap: bool,
}

pub struct D2DRenderer {
    pub d3d_device: ID3D11Device,
    pub d3d_ctx: ID3D11DeviceContext,
    pub d2d_factory: ID2D1Factory1,
    pub _d2d_device: ID2D1Device,
    pub ctx: ID2D1DeviceContext,
    pub dwrite: IDWriteFactory,
    pub dcomp_device: IDCompositionDevice,
    pub _dcomp_target: IDCompositionTarget,
    pub _dcomp_visual: IDCompositionVisual,
    pub swap_chain: IDXGISwapChain1,
    pub target_bitmap: ID2D1Bitmap1,
    pub solid_brush: ID2D1SolidColorBrush,
    pub round_stroke: ID2D1StrokeStyle,
    pub dashed_stroke: ID2D1StrokeStyle,
    pub dpi_scale: f32,
    pub width_px: u32,
    pub height_px: u32,
    pub language: AppLanguage,
    text_formats: HashMap<TextStyleKey, IDWriteTextFormat>,
    album_bitmap_key: u64,
    album_bitmap: Option<ID2D1Bitmap>,
    album_blur_bitmap: Option<ID2D1Bitmap>,
    wallpaper_key: String,
    wallpaper_bitmap: Option<ID2D1Bitmap>,
}

pub fn to_color(c: Rgba) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    }
}

pub fn to_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    }
}

pub fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

impl D2DRenderer {
    pub fn new(hwnd: HWND, logical_w: u32, logical_h: u32, dpi_scale: f32) -> Result<Self> {
        unsafe {
            let feature_levels = [
                D3D_FEATURE_LEVEL_11_1,
                D3D_FEATURE_LEVEL_11_0,
                D3D_FEATURE_LEVEL_10_1,
                D3D_FEATURE_LEVEL_10_0,
            ];
            let mut d3d_device: Option<ID3D11Device> = None;
            let mut d3d_ctx: Option<ID3D11DeviceContext> = None;

            let hr = D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut d3d_device),
                None,
                Some(&mut d3d_ctx),
            );
            if hr.is_err() {
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_WARP,
                    None,
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    Some(&feature_levels),
                    D3D11_SDK_VERSION,
                    Some(&mut d3d_device),
                    None,
                    Some(&mut d3d_ctx),
                )?;
            }

            let d3d_device = d3d_device.unwrap();
            let d3d_ctx = d3d_ctx.unwrap();
            let dxgi_device: IDXGIDevice = d3d_device.cast()?;
            let adapter = dxgi_device.GetAdapter()?;
            let dxgi_factory: IDXGIFactory2 = adapter.GetParent()?;

            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d_device = d2d_factory.CreateDevice(&dxgi_device)?;
            let ctx = d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let width_px = ((logical_w as f32) * dpi_scale).round().max(1.0) as u32;
            let height_px = ((logical_h as f32) * dpi_scale).round().max(1.0) as u32;

            let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width_px,
                Height: height_px,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                Stereo: false.into(),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: windows::Win32::Graphics::Dxgi::DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                Flags: 0,
            };

            let swap_chain: IDXGISwapChain1 =
                dxgi_factory.CreateSwapChainForComposition(&dxgi_device, &sc_desc, None)?;

            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)?;
            let dcomp_target = dcomp_device.CreateTargetForHwnd(hwnd, true)?;
            let dcomp_visual = dcomp_device.CreateVisual()?;
            dcomp_visual.SetContent(&swap_chain)?;
            dcomp_target.SetRoot(&dcomp_visual)?;
            dcomp_device.Commit()?;

            let surface: IDXGISurface = swap_chain.GetBuffer(0)?;
            let bmp_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0 * dpi_scale,
                dpiY: 96.0 * dpi_scale,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let target_bitmap = ctx.CreateBitmapFromDxgiSurface(&surface, Some(&bmp_props))?;
            ctx.SetTarget(&target_bitmap);
            ctx.SetDpi(96.0 * dpi_scale, 96.0 * dpi_scale);

            let solid_brush = ctx.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 1.0,
                },
                None,
            )?;

            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                ..Default::default()
            };
            let round_stroke = ID2D1Factory::CreateStrokeStyle(&d2d_factory, &stroke_props, None)?;
            let dash_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                dashStyle: D2D1_DASH_STYLE_CUSTOM,
                dashOffset: 0.0,
            };
            let dashed_stroke =
                ID2D1Factory::CreateStrokeStyle(&d2d_factory, &dash_props, Some(&[4.0, 3.5]))?;

            Ok(Self {
                d3d_device,
                d3d_ctx,
                d2d_factory,
                _d2d_device: d2d_device,
                ctx,
                dwrite,
                dcomp_device,
                _dcomp_target: dcomp_target,
                _dcomp_visual: dcomp_visual,
                swap_chain,
                target_bitmap,
                solid_brush,
                round_stroke,
                dashed_stroke,
                dpi_scale,
                width_px,
                height_px,
                language: AppLanguage::Vi,
                text_formats: HashMap::new(),
                album_bitmap_key: 0,
                album_bitmap: None,
                album_blur_bitmap: None,
                wallpaper_key: String::new(),
                wallpaper_bitmap: None,
            })
        }
    }

    pub fn begin_frame(&self) {
        unsafe {
            self.ctx.BeginDraw();
            self.ctx.SetTransform(&Matrix3x2::identity());
            self.ctx.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
    }

    pub fn end_frame(&self) -> Result<()> {
        unsafe {
            self.ctx.EndDraw(None, None)?;
            self.swap_chain.Present(1, windows::Win32::Graphics::Dxgi::DXGI_PRESENT(0)).ok()?;
            self.dcomp_device.Commit()?;
            Ok(())
        }
    }

    pub fn end_frame_and_capture(&self, out_path: &Path, crop_logical: Option<Rect>) -> Result<()> {
        unsafe {
            self.ctx.EndDraw(None, None)?;
        }
        // Capture backbuffer 0 BEFORE Present flips it to the front!
        self.save_backbuffer_png(out_path, crop_logical)?;
        unsafe {
            self.swap_chain.Present(1, windows::Win32::Graphics::Dxgi::DXGI_PRESENT(0)).ok()?;
            self.dcomp_device.Commit()?;
        }
        Ok(())
    }

    pub fn brush(&self, c: Rgba) -> &ID2D1SolidColorBrush {
        unsafe {
            self.solid_brush.SetColor(&to_color(c));
        }
        &self.solid_brush
    }

    pub fn fill_round_rect(&self, r: Rect, rad: f32, c: Rgba) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: to_rect(r),
                radiusX: rad,
                radiusY: rad,
            };
            self.ctx.FillRoundedRectangle(&rr, self.brush(c));
        }
    }

    pub fn stroke_round_rect(&self, r: Rect, rad: f32, c: Rgba, width: f32) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: to_rect(r),
                radiusX: rad,
                radiusY: rad,
            };
            self.ctx.DrawRoundedRectangle(&rr, self.brush(c), width, None);
        }
    }

    pub fn stroke_dashed_round_rect(&self, r: Rect, rad: f32, c: Rgba, width: f32) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: to_rect(r),
                radiusX: rad,
                radiusY: rad,
            };
            self.ctx
                .DrawRoundedRectangle(&rr, self.brush(c), width, &self.dashed_stroke);
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, c: Rgba) {
        unsafe {
            let e = D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: radius,
                radiusY: radius,
            };
            self.ctx.FillEllipse(&e, self.brush(c));
        }
    }

    pub fn fill_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        unsafe {
            let e = D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: rx,
                radiusY: ry,
            };
            self.ctx.FillEllipse(&e, self.brush(c));
        }
    }

    pub fn stroke_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba, width: f32) {
        unsafe {
            let e = D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: rx,
                radiusY: ry,
            };
            self.ctx.DrawEllipse(&e, self.brush(c), width, None);
        }
    }

    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, c: Rgba, width: f32) {
        unsafe {
            self.ctx.DrawLine(
                pt(x1, y1),
                pt(x2, y2),
                self.brush(c),
                width,
                Some(&self.round_stroke),
            );
        }
    }

    pub fn linear_gradient_brush(
        &self,
        start: (f32, f32),
        end: (f32, f32),
        stops: &[(f32, Rgba)],
    ) -> Result<ID2D1LinearGradientBrush> {
        unsafe {
            let d2d_stops: Vec<D2D1_GRADIENT_STOP> = stops
                .iter()
                .map(|(pos, col)| D2D1_GRADIENT_STOP {
                    position: *pos,
                    color: to_color(*col),
                })
                .collect();
            let collection = ID2D1RenderTarget::CreateGradientStopCollection(
                &self.ctx,
                &d2d_stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: pt(start.0, start.1),
                endPoint: pt(end.0, end.1),
            };
            self.ctx.CreateLinearGradientBrush(&props, None, &collection)
        }
    }

    pub fn radial_gradient_brush(
        &self,
        center: (f32, f32),
        rx: f32,
        ry: f32,
        stops: &[(f32, Rgba)],
    ) -> Result<ID2D1RadialGradientBrush> {
        unsafe {
            let d2d_stops: Vec<D2D1_GRADIENT_STOP> = stops
                .iter()
                .map(|(pos, col)| D2D1_GRADIENT_STOP {
                    position: *pos,
                    color: to_color(*col),
                })
                .collect();
            let collection = ID2D1RenderTarget::CreateGradientStopCollection(
                &self.ctx,
                &d2d_stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(center.0, center.1),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: rx,
                radiusY: ry,
            };
            self.ctx.CreateRadialGradientBrush(&props, None, &collection)
        }
    }

    /// Creates Notch main body geometry with independent top & bottom corner radii
    pub fn build_notch_body_geometry(
        &self,
        r: Rect,
        top_r: f32,
        bot_r: f32,
    ) -> Result<ID2D1PathGeometry> {
        unsafe {
            let tr = top_r.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
            let br = bot_r.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
            let geom = self.d2d_factory.CreatePathGeometry()?;
            let sink = geom.Open()?;

            sink.BeginFigure(pt(r.x + tr, r.y), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(pt(r.right() - tr, r.y));
            if tr > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(r.right(), r.y + tr),
                    size: D2D_SIZE_F { width: tr, height: tr },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(r.right(), r.bottom() - br));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(r.right() - br, r.bottom()),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(r.x + br, r.bottom()));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(r.x, r.bottom() - br),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(r.x, r.y + tr));
            if tr > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(r.x + tr, r.y),
                    size: D2D_SIZE_F { width: tr, height: tr },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            Ok(geom.into())
        }
    }

    /// Unified continuous Classic MacBook Notch path: flat top at `body.y`, smooth concave left &
    /// right ears seamlessly flowing into the vertical sides and rounded bottom corners (ZERO seam!).
    pub fn build_classic_notch_geometry(
        &self,
        body: Rect,
        ear: f32,
        bot_r: f32,
    ) -> Result<ID2D1PathGeometry> {
        unsafe {
            let e = ear.clamp(0.0, (body.h * 0.65).max(0.0));
            let br = bot_r.min(body.w * 0.5).min((body.h - e).max(2.0)).max(0.0);
            let geom = self.d2d_factory.CreatePathGeometry()?;
            let sink = geom.Open()?;

            sink.BeginFigure(pt(body.x - e, body.y), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(pt(body.right() + e, body.y));
            if e > 0.4 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.right(), body.y + e),
                    size: D2D_SIZE_F { width: e, height: e },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.right(), body.bottom() - br));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.right() - br, body.bottom()),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.x + br, body.bottom()));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.x, body.bottom() - br),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.x, body.y + e));
            if e > 0.4 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.x - e, body.y),
                    size: D2D_SIZE_F { width: e, height: e },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            Ok(geom.into())
        }
    }

    /// Open rim stroke for Classic Notch: gracefully outlines both concave ears, sides, and
    /// rounded bottom while leaving the top screen-bezel edge clean and borderless.
    pub fn build_classic_notch_rim_geometry(
        &self,
        body: Rect,
        ear: f32,
        bot_r: f32,
    ) -> Result<ID2D1PathGeometry> {
        unsafe {
            let e = ear.clamp(0.0, (body.h * 0.65).max(0.0));
            let br = bot_r.min(body.w * 0.5).min((body.h - e).max(2.0)).max(0.0);
            let geom = self.d2d_factory.CreatePathGeometry()?;
            let sink = geom.Open()?;

            sink.BeginFigure(pt(body.x - e, body.y + 0.5), D2D1_FIGURE_BEGIN_HOLLOW);
            if e > 0.4 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.x, body.y + e),
                    size: D2D_SIZE_F { width: e, height: e },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.x, body.bottom() - br));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.x + br, body.bottom()),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.right() - br, body.bottom()));
            if br > 0.2 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.right(), body.bottom() - br),
                    size: D2D_SIZE_F { width: br, height: br },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.AddLine(pt(body.right(), body.y + e));
            if e > 0.4 {
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(body.right() + e, body.y + 0.5),
                    size: D2D_SIZE_F { width: e, height: e },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
            }
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            sink.Close()?;
            Ok(geom.into())
        }
    }

    /// Draws classic concave MacBook-style ears matching SVG `M 0 0 L 22 0 L 22 22 A 22 22 0 0 0 0 0 Z`
    pub fn draw_classic_ears(&self, body: Rect, ear: f32, fill: Rgba) {
        if ear < 1.0 {
            return;
        }
        unsafe {
            // Left concave ear
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    let x0 = body.x - ear;
                    let y0 = body.y;
                    sink.BeginFigure(pt(x0, y0), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(body.x + 0.6, y0));
                    sink.AddLine(pt(body.x + 0.6, y0 + ear));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: pt(x0, y0),
                        size: D2D_SIZE_F { width: ear, height: ear },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.ctx.FillGeometry(&geom, self.brush(fill), None);
                }
            }
            // Right concave ear
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    let x1 = body.right() + ear;
                    let y0 = body.y;
                    sink.BeginFigure(pt(x1, y0), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(body.right() - 0.6, y0));
                    sink.AddLine(pt(body.right() - 0.6, y0 + ear));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: pt(x1, y0),
                        size: D2D_SIZE_F { width: ear, height: ear },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.ctx.FillGeometry(&geom, self.brush(fill), None);
                }
            }
        }
    }

    /// Renders signature bottom-rising flowing ambient light wave clipped inside Notch body
    pub fn draw_ambient_wave(
        &self,
        body: Rect,
        body_geom: &ID2D1PathGeometry,
        glow: [Rgba; 3],
        intensity: f32,
        phase: f32,
        expanded: bool,
    ) {
        if intensity <= 0.02 {
            return;
        }
        unsafe {
            let ambient_h = body.h * 0.76;
            let top_y = body.bottom() - ambient_h;
            let mask_stops = [
                (0.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                (0.34, Rgba::new(0.0, 0.0, 0.0, 0.12)),
                (0.70, Rgba::new(0.0, 0.0, 0.0, 0.52)),
                (1.0, Rgba::new(0.0, 0.0, 0.0, if expanded { 0.88 } else { 0.68 })),
            ];
            let Ok(mask_brush) = self.linear_gradient_brush(
                (body.x, top_y),
                (body.x, body.bottom()),
                &mask_stops,
            ) else {
                return;
            };

            let geom_ref: ID2D1Geometry = body_geom.cast().unwrap();
            let brush_ref: ID2D1Brush = mask_brush.cast().unwrap();
            let layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: to_rect(body),
                geometricMask: std::mem::ManuallyDrop::new(Some(geom_ref)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(Some(brush_ref)),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };

            self.ctx.PushLayer(&layer_params, None);

            // Flowing multi-stop horizontal wave (rich C# nusa-ambient parity)
            let drift = phase.sin() * 68.0;
            let wave_alpha = 0.72 * intensity;
            if let Ok(wave_brush) = self.linear_gradient_brush(
                (body.x - 110.0 + drift, body.bottom()),
                (body.right() + 110.0 + drift, body.bottom()),
                &[
                    (0.0, glow[0].with_alpha(wave_alpha)),
                    (0.50, glow[1].with_alpha(wave_alpha)),
                    (1.0, glow[2].with_alpha(wave_alpha)),
                ],
            ) {
                self.ctx.FillRectangle(&to_rect(body), &wave_brush);
            }

            // Iconic luminous bottom-center white orb (matching C# nusa-ambient-orb!)
            let orb1_x = body.x + body.w * 0.5 + (phase * 0.65).sin() * (body.w * 0.10);
            let orb2_x = body.x + body.w * 0.5 - (phase * 0.52 + 1.4).sin() * (body.w * 0.16);
            if let Ok(orb1) = self.radial_gradient_brush(
                (orb1_x, body.bottom() + 4.0),
                125.0,
                64.0,
                &[
                    (0.0, Rgba::new(1.0, 1.0, 1.0, 0.44 * intensity)),
                    (0.36, Rgba::new(0.86, 0.94, 1.0, 0.18 * intensity)),
                    (0.70, glow[1].with_alpha(0.08 * intensity)),
                    (1.0, Rgba::new(1.0, 1.0, 1.0, 0.0)),
                ],
            ) {
                let e = D2D1_ELLIPSE {
                    point: pt(orb1_x, body.bottom() + 4.0),
                    radiusX: 125.0,
                    radiusY: 64.0,
                };
                self.ctx.FillEllipse(&e, &orb1);
            }
            if let Ok(orb2) = self.radial_gradient_brush(
                (orb2_x, body.bottom() + 8.0),
                104.0,
                48.0,
                &[
                    (0.0, Rgba::new(1.0, 1.0, 1.0, 0.22 * intensity)),
                    (0.52, Rgba::new(1.0, 1.0, 1.0, 0.05 * intensity)),
                    (1.0, Rgba::new(1.0, 1.0, 1.0, 0.0)),
                ],
            ) {
                let e = D2D1_ELLIPSE {
                    point: pt(orb2_x, body.bottom() + 8.0),
                    radiusX: 104.0,
                    radiusY: 48.0,
                };
                self.ctx.FillEllipse(&e, &orb2);
            }

            self.ctx.PopLayer();

            // Drop ManuallyDrop fields cleanly
            let mut params_drop = layer_params;
            std::mem::ManuallyDrop::drop(&mut params_drop.geometricMask);
            std::mem::ManuallyDrop::drop(&mut params_drop.opacityBrush);
        }
    }

    /// Draws an arc ring (used for Battery conic ring)
    pub fn draw_arc_ring(
        &self,
        cx: f32,
        cy: f32,
        radius: f32,
        fraction: f32,
        fg: Rgba,
        bg: Rgba,
        stroke_w: f32,
    ) {
        self.stroke_ellipse(cx, cy, radius, radius, bg, stroke_w);
        let frac = fraction.clamp(0.0, 1.0);
        if frac <= 0.01 {
            return;
        }
        if frac >= 0.995 {
            self.stroke_ellipse(cx, cy, radius, radius, fg, stroke_w);
            return;
        }
        unsafe {
            let start_angle = -std::f32::consts::FRAC_PI_2;
            let sweep = frac * std::f32::consts::TAU;
            let end_angle = start_angle + sweep;
            let sx = cx + radius * start_angle.cos();
            let sy = cy + radius * start_angle.sin();
            let ex = cx + radius * end_angle.cos();
            let ey = cy + radius * end_angle.sin();

            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(sx, sy), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: pt(ex, ey),
                        size: D2D_SIZE_F {
                            width: radius,
                            height: radius,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: if sweep > std::f32::consts::PI {
                            windows::Win32::Graphics::Direct2D::D2D1_ARC_SIZE_LARGE
                        } else {
                            D2D1_ARC_SIZE_SMALL
                        },
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.ctx.DrawGeometry(&geom, self.brush(fg), stroke_w, Some(&self.round_stroke));
                }
            }
        }
    }

    pub fn draw_quad_curve(
        &self,
        p0: (f32, f32),
        cp: (f32, f32),
        p2: (f32, f32),
        c: Rgba,
        width: f32,
    ) {
        unsafe {
            // Convert quadratic Bezier (p0, cp, p2) to exact cubic Bezier
            let c1 = (p0.0 + (2.0 / 3.0) * (cp.0 - p0.0), p0.1 + (2.0 / 3.0) * (cp.1 - p0.1));
            let c2 = (p2.0 + (2.0 / 3.0) * (cp.0 - p2.0), p2.1 + (2.0 / 3.0) * (cp.1 - p2.1));
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(p0.0, p0.1), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: pt(c1.0, c1.1),
                        point2: pt(c2.0, c2.1),
                        point3: pt(p2.0, p2.1),
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.ctx.DrawGeometry(&geom, self.brush(c), width, Some(&self.round_stroke));
                }
            }
        }
    }

    pub fn fill_and_stroke_polygon(
        &self,
        points: &[(f32, f32)],
        fill: Option<Rgba>,
        stroke: Option<(Rgba, f32)>,
    ) {
        if points.len() < 3 {
            return;
        }
        unsafe {
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(points[0].0, points[0].1), D2D1_FIGURE_BEGIN_FILLED);
                    for p in &points[1..] {
                        sink.AddLine(pt(p.0, p.1));
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    if let Some(f) = fill {
                        self.ctx.FillGeometry(&geom, self.brush(f), None);
                    }
                    if let Some((s, w)) = stroke {
                        self.ctx.DrawGeometry(&geom, self.brush(s), w, Some(&self.round_stroke));
                    }
                }
            }
        }
    }

    pub fn text_format(&mut self, size: f32, weight: u16, align: u8, wrap: bool) -> IDWriteTextFormat {
        let key = TextStyleKey {
            size_x10: (size * 10.0).round() as u16,
            weight,
            align,
            wrap,
        };
        if let Some(fmt) = self.text_formats.get(&key) {
            return fmt.clone();
        }
        unsafe {
            let dw_weight = match weight {
                700.. => DWRITE_FONT_WEIGHT_BOLD,
                600..=699 => DWRITE_FONT_WEIGHT_SEMI_BOLD,
                500..=599 => DWRITE_FONT_WEIGHT_MEDIUM,
                _ => DWRITE_FONT_WEIGHT_NORMAL,
            };
            let fmt = self
                .dwrite
                .CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT(dw_weight.0),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!("vi-VN"),
                )
                .unwrap();

            let ta: DWRITE_TEXT_ALIGNMENT = match align {
                1 => DWRITE_TEXT_ALIGNMENT_CENTER,
                2 => DWRITE_TEXT_ALIGNMENT_TRAILING,
                _ => DWRITE_TEXT_ALIGNMENT_LEADING,
            };
            let _ = fmt.SetTextAlignment(ta);
            let _ = fmt.SetParagraphAlignment(if wrap {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            });
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
            if !wrap {
                if let Ok(ellipsis) = self.dwrite.CreateEllipsisTrimmingSign(&fmt) {
                    let trim = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    let _ = fmt.SetTrimming(&trim, &ellipsis);
                }
            }
            self.text_formats.insert(key, fmt.clone());
            fmt
        }
    }

    pub fn measure_text_width(&mut self, text: &str, size: f32, weight: u16) -> f32 {
        let resolved = crate::i18n::translate(self.language, text);
        let fmt = self.text_format(size, weight, 0, false);
        let wide: Vec<u16> = resolved.encode_utf16().collect();
        unsafe {
            if let Ok(layout) = self.dwrite.CreateTextLayout(&wide, &fmt, 2000.0, 100.0) {
                let mut metrics = Default::default();
                if layout.GetMetrics(&mut metrics).is_ok() {
                    return metrics.widthIncludingTrailingWhitespace;
                }
            }
        }
        (resolved.chars().count() as f32) * size * 0.55
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        r: Rect,
        size: f32,
        weight: u16,
        color: Rgba,
        align: u8,
        wrap: bool,
    ) {
        if text.is_empty() || r.w <= 1.0 || r.h <= 1.0 {
            return;
        }
        let resolved = crate::i18n::translate(self.language, text);
        let fmt = self.text_format(size, weight, align, wrap);
        let wide: Vec<u16> = resolved.encode_utf16().collect();
        unsafe {
            self.solid_brush.SetColor(&to_color(color));
            self.ctx.DrawText(
                &wide,
                &fmt,
                &to_rect(r),
                &self.solid_brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    /// True 60fps DirectWrite Karaoke sweep text renderer!
    /// Draws the unsung base line in `unsung_col`, then clips & illuminates each wrapped visual line
    /// left-to-right proportionally in radiant `sung_col` + subtle `glow_col` halo (works identically
    /// for 1-line Compact Pill, left-aligned Split Lyrics, and centered 2-line Full Karaoke Stage!).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_karaoke_text(
        &mut self,
        text: &str,
        r: Rect,
        size: f32,
        weight: u16,
        unsung_col: Rgba,
        sung_col: Rgba,
        glow_col: Rgba,
        align: u8,
        wrap: bool,
        progress: f32,
    ) {
        if text.is_empty() || r.w <= 1.0 || r.h <= 1.0 {
            return;
        }
        let prog = progress.clamp(0.0, 1.0);
        let fmt = self.text_format(size, weight, align, wrap);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout) = self.dwrite.CreateTextLayout(&wide, &fmt, r.w, r.h) else {
                self.draw_text(text, r, size, weight, sung_col, align, wrap);
                return;
            };
            let origin = pt(r.x, r.y);

            // Pass 1: Unsung dimmed base text
            self.solid_brush.SetColor(&to_color(unsung_col));
            self.ctx.DrawTextLayout(origin, &layout, &self.solid_brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);

            if prog <= 0.004 {
                return;
            }

            // Query wrapped line metrics from DirectWrite so multi-line lyrics sweep line-by-line!
            let mut line_metrics = [windows::Win32::Graphics::DirectWrite::DWRITE_LINE_METRICS::default(); 8];
            let mut actual_lines = 0u32;
            let _ = layout.GetLineMetrics(Some(&mut line_metrics), &mut actual_lines);
            let line_count = (actual_lines as usize).min(line_metrics.len());

            if line_count == 0 {
                // Fallback single-rect sweep
                let clip_r = Rect::new(r.x, r.y, r.w * prog, r.h);
                self.push_clip(clip_r);
                self.solid_brush.SetColor(&to_color(sung_col));
                self.ctx.DrawTextLayout(origin, &layout, &self.solid_brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);
                self.pop_clip();
                return;
            }

            // Compute total layout metrics for vertical centering offset when `!wrap`
            let mut full_m = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
            let _ = layout.GetMetrics(&mut full_m);
            let mut cur_y = r.y + full_m.top;
            let total_u16: usize = line_metrics[..line_count]
                .iter()
                .map(|m| m.length.saturating_sub(m.newlineLength) as usize)
                .sum::<usize>()
                .max(1);
            let target_pos = prog * (total_u16 as f32);

            let mut acc_u16 = 0usize;
            let mut text_pos_u32 = 0u32;
            for lm in &line_metrics[..line_count] {
                let vis_len = lm.length.saturating_sub(lm.newlineLength) as usize;
                let line_h = lm.height.max(1.0);
                if vis_len > 0 && target_pos > acc_u16 as f32 {
                    let line_frac = ((target_pos - acc_u16 as f32) / (vis_len as f32)).clamp(0.0, 1.0);
                    // Measure exact start & end X of this specific line (handles Center / Left / Right align!)
                    let mut x0 = 0.0f32;
                    let mut y0 = 0.0f32;
                    let mut hm0 = windows::Win32::Graphics::DirectWrite::DWRITE_HIT_TEST_METRICS::default();
                    let _ = layout.HitTestTextPosition(text_pos_u32, false, &mut x0, &mut y0, &mut hm0);

                    let mut x1 = r.w;
                    let mut y1 = 0.0f32;
                    let mut hm1 = windows::Win32::Graphics::DirectWrite::DWRITE_HIT_TEST_METRICS::default();
                    let last_idx = text_pos_u32 + (vis_len as u32).saturating_sub(1);
                    let _ = layout.HitTestTextPosition(last_idx, true, &mut x1, &mut y1, &mut hm1);

                    let line_left = r.x + x0.min(x1).max(0.0);
                    let line_w = (x1 - x0).abs().max(4.0);
                    let sweep_w = (line_w * line_frac).ceil() + 1.0;
                    let clip_r = Rect::new(
                        (line_left - 2.0).max(r.x),
                        (cur_y - 1.5).max(r.y),
                        (sweep_w + 4.0).min(r.right() - (line_left - 2.0).max(r.x)),
                        (line_h + 3.0).min(r.bottom() - (cur_y - 1.5).max(r.y)),
                    );

                    if clip_r.w > 0.5 && clip_r.h > 0.5 {
                        self.push_clip(clip_r);
                        // Soft radiant karaoke glow pass behind sung characters
                        if glow_col.a > 0.01 {
                            self.solid_brush.SetColor(&to_color(glow_col));
                            self.ctx.DrawTextLayout(
                                pt(r.x, r.y + 0.9),
                                &layout,
                                &self.solid_brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            );
                        }
                        // Crisp bright sung Karaoke text pass
                        self.solid_brush.SetColor(&to_color(sung_col));
                        self.ctx.DrawTextLayout(
                            origin,
                            &layout,
                            &self.solid_brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        );
                        self.pop_clip();
                    }
                }
                acc_u16 += vis_len;
                text_pos_u32 += lm.length;
                cur_y += line_h;
            }
        }
    }

    /// Uploads album art BGRA pixels (and a silky 12x12 area-averaged blurred backdrop bitmap)
    /// into GPU memory only when thumbnail_key changes.
    pub fn ensure_album_bitmap(&mut self, key: u64, w: u32, h: u32, bgra: &[u8]) -> Option<ID2D1Bitmap> {
        if key == 0 || w == 0 || h == 0 || bgra.len() < (w * h * 4) as usize {
            self.album_bitmap_key = 0;
            self.album_bitmap = None;
            self.album_blur_bitmap = None;
            return None;
        }
        if self.album_bitmap_key == key && self.album_bitmap.is_some() {
            return self.album_bitmap.clone();
        }
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let size = windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width: w, height: h };
            if let Ok(bmp) = ID2D1RenderTarget::CreateBitmap(&self.ctx, size, Some(bgra.as_ptr() as *const _), w * 4, &props) {
                let bw = 12u32;
                let bh = 12u32;
                let mut blur_px = vec![0u8; (bw * bh * 4) as usize];
                for by in 0..bh {
                    let sy0 = (by * h / bh).min(h - 1);
                    let sy1 = (((by + 1) * h + bh - 1) / bh).clamp(sy0 + 1, h);
                    for bx in 0..bw {
                        let sx0 = (bx * w / bw).min(w - 1);
                        let sx1 = (((bx + 1) * w + bw - 1) / bw).clamp(sx0 + 1, w);
                        let (mut rb, mut rg, mut rr, mut ra, mut cnt) = (0u32, 0u32, 0u32, 0u32, 0u32);
                        for sy in sy0..sy1 {
                            for sx in sx0..sx1 {
                                let idx = ((sy * w + sx) * 4) as usize;
                                rb += bgra[idx] as u32;
                                rg += bgra[idx + 1] as u32;
                                rr += bgra[idx + 2] as u32;
                                ra += bgra[idx + 3] as u32;
                                cnt += 1;
                            }
                        }
                        let c = cnt.max(1);
                        let out_i = ((by * bw + bx) * 4) as usize;
                        blur_px[out_i] = (rb / c) as u8;
                        blur_px[out_i + 1] = (rg / c) as u8;
                        blur_px[out_i + 2] = (rr / c) as u8;
                        blur_px[out_i + 3] = (ra / c) as u8;
                    }
                }
                let bsize = windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width: bw, height: bh };
                self.album_blur_bitmap = ID2D1RenderTarget::CreateBitmap(
                    &self.ctx,
                    bsize,
                    Some(blur_px.as_ptr() as *const _),
                    bw * 4,
                    &props,
                )
                .ok();
                self.album_bitmap_key = key;
                self.album_bitmap = Some(bmp.clone());
                return Some(bmp);
            }
        }
        None
    }

    /// Draws the subtle full-bleed blurred album artwork backdrop (v2.5 `blur-2xl opacity-22` parity).
    pub fn draw_blurred_album_backdrop(&self, bounds: Rect, opacity: f32) {
        let Some(ref blur) = self.album_blur_bitmap else {
            return;
        };
        unsafe {
            let dst = to_rect(bounds);
            ID2D1RenderTarget::DrawBitmap(
                &self.ctx,
                blur,
                Some(&dst),
                opacity.clamp(0.0, 1.0),
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }

    /// Decodes a JPEG/PNG/WEBP/BMP byte slice into a premultiplied Direct2D GPU bitmap using built-in Windows WIC.
    fn decode_wic_bitmap(&self, bytes: &[u8]) -> Option<ID2D1Bitmap> {
        if bytes.is_empty() || bytes.len() > 20 * 1024 * 1024 {
            return None;
        }
        unsafe {
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
            let stream = wic.CreateStream().ok()?;
            stream.InitializeFromMemory(bytes).ok()?;
            let decoder = wic
                .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let mut w = 0u32;
            let mut h = 0u32;
            frame.GetSize(&mut w, &mut h).ok()?;
            if w == 0 || h == 0 || w > 8192 || h > 8192 {
                return None;
            }
            let conv = wic.CreateFormatConverter().ok()?;
            conv.Initialize(
                &frame,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
            .ok()?;
            let stride = w * 4;
            let mut pixels = vec![0u8; (stride as usize) * (h as usize)];
            conv.CopyPixels(std::ptr::null(), stride, &mut pixels).ok()?;

            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let size = windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width: w, height: h };
            ID2D1RenderTarget::CreateBitmap(&self.ctx, size, Some(pixels.as_ptr() as *const _), stride, &props).ok()
        }
    }

    fn ensure_wallpaper_bitmap(&mut self, custom_path: &str, use_custom: bool) -> Option<ID2D1Bitmap> {
        let key = if use_custom && !custom_path.trim().is_empty() {
            format!("file:{}", custom_path.trim())
        } else {
            "builtin:cat-aurora".to_string()
        };
        if self.wallpaper_key == key && self.wallpaper_bitmap.is_some() {
            return self.wallpaper_bitmap.clone();
        }
        let bmp = if use_custom && !custom_path.trim().is_empty() {
            std::fs::read(custom_path.trim())
                .ok()
                .and_then(|b| self.decode_wic_bitmap(&b))
                .or_else(|| self.decode_wic_bitmap(EMBEDDED_CAT_WALLPAPER))
        } else {
            self.decode_wic_bitmap(EMBEDDED_CAT_WALLPAPER)
        };
        self.wallpaper_key = key;
        self.wallpaper_bitmap = bmp.clone();
        bmp
    }

    /// Renders the configured App Background (embedded Cat Aurora wallpaper, Custom Image, Starfield, Aurora Waves, or Cyber Grid).
    pub fn draw_app_background(
        &mut self,
        bounds: Rect,
        clip_geom: Option<&ID2D1PathGeometry>,
        bg: AppBackground,
        custom_path: &str,
        opacity_pct: u8,
        glow: [Rgba; 3],
        phase: f32,
        light_mode: bool,
    ) {
        if bg == AppBackground::Obsidian || bounds.w <= 2.0 || bounds.h <= 2.0 {
            return;
        }
        let base_alpha = (opacity_pct as f32 / 100.0).clamp(0.12, 0.88);
        let alpha = if light_mode { base_alpha * 0.42 } else { base_alpha };

        // Ensure wallpaper bitmap is cached before pushing any Direct2D layer
        let bmp_opt = match bg {
            AppBackground::CatAurora => self.ensure_wallpaper_bitmap("", false),
            AppBackground::CustomImage => self.ensure_wallpaper_bitmap(custom_path, true),
            _ => None,
        };

        unsafe {
            let mut layer_params: Option<D2D1_LAYER_PARAMETERS1> = None;
            if let Some(geom) = clip_geom {
                let geom_ref: ID2D1Geometry = geom.cast().unwrap();
                let params = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: to_rect(bounds),
                    geometricMask: std::mem::ManuallyDrop::new(Some(geom_ref)),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.ctx.PushLayer(&params, None);
                layer_params = Some(params);
            } else {
                self.push_clip(bounds);
            }

            match bg {
                AppBackground::CatAurora | AppBackground::CustomImage => {
                    if let Some(ref bmp) = bmp_opt {
                        let bsz = bmp.GetSize();
                        if bsz.width > 1.0 && bsz.height > 1.0 {
                            let target_ar = bounds.w / bounds.h;
                            let img_ar = bsz.width / bsz.height;
                            let src = if img_ar > target_ar {
                                let crop_w = bsz.height * target_ar;
                                // Bias slightly right so Mẻ sitting on the right stays framed nicely!
                                let sx = (bsz.width - crop_w) * 0.72;
                                D2D_RECT_F { left: sx, top: 0.0, right: sx + crop_w, bottom: bsz.height }
                            } else {
                                let crop_h = bsz.width / target_ar;
                                let sy = (bsz.height - crop_h) * 0.55;
                                D2D_RECT_F { left: 0.0, top: sy, right: bsz.width, bottom: sy + crop_h }
                            };
                            ID2D1RenderTarget::DrawBitmap(
                                &self.ctx,
                                bmp,
                                Some(&to_rect(bounds)),
                                alpha,
                                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                                Some(&src),
                            );
                        }
                    }
                    // Subtle theme-color atmospheric glaze so the wallpaper harmonizes with the selected accent!
                    if let Ok(gb) = self.linear_gradient_brush(
                        (bounds.x, bounds.y),
                        (bounds.right(), bounds.bottom()),
                        &[
                            (0.0, glow[0].with_alpha(alpha * 0.20)),
                            (0.55, glow[1].with_alpha(alpha * 0.12)),
                            (1.0, glow[2].with_alpha(alpha * 0.22)),
                        ],
                    ) {
                        self.ctx.FillRectangle(&to_rect(bounds), &gb);
                    }
                }
                AppBackground::Starfield => {
                    if let Ok(n1) = self.radial_gradient_brush(
                        (bounds.x + bounds.w * 0.78, bounds.y + bounds.h * 0.25),
                        bounds.w * 0.48,
                        bounds.h * 0.52,
                        &[
                            (0.0, glow[0].with_alpha(alpha * 0.42)),
                            (0.6, glow[1].with_alpha(alpha * 0.14)),
                            (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                        ],
                    ) {
                        self.ctx.FillRectangle(&to_rect(bounds), &n1);
                    }
                    if let Ok(n2) = self.radial_gradient_brush(
                        (bounds.x + bounds.w * 0.20, bounds.y + bounds.h * 0.80),
                        bounds.w * 0.45,
                        bounds.h * 0.45,
                        &[
                            (0.0, glow[2].with_alpha(alpha * 0.36)),
                            (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                        ],
                    ) {
                        self.ctx.FillRectangle(&to_rect(bounds), &n2);
                    }
                    // 38 deterministic crisp stars with gentle twinkle
                    for i in 0..38u32 {
                        let hx = ((i.wrapping_mul(2654435761) >> 8) & 0xFFFF) as f32 / 65535.0;
                        let hy = ((i.wrapping_mul(2246822519).wrapping_add(1337) >> 8) & 0xFFFF) as f32 / 65535.0;
                        let sx = bounds.x + 12.0 + hx * (bounds.w - 24.0).max(1.0);
                        let sy = bounds.y + 12.0 + hy * (bounds.h - 24.0).max(1.0);
                        let twinkle = 0.45 + 0.55 * (phase * 1.4 + (i as f32) * 0.9).sin().abs();
                        let sr = if i % 7 == 0 { 1.8 } else if i % 3 == 0 { 1.25 } else { 0.85 };
                        let col = if i % 5 == 0 {
                            glow[0].with_alpha(alpha * twinkle * 0.95)
                        } else if light_mode {
                            glow[1].with_alpha(alpha * twinkle * 0.85)
                        } else {
                            Rgba::new(1.0, 1.0, 1.0, alpha * twinkle * 0.90)
                        };
                        self.fill_circle(sx, sy, sr, col);
                    }
                }
                AppBackground::AuroraWaves => {
                    for (idx, (y_frac, rx_f, ry_f, c)) in [
                        (0.22f32, 0.52f32, 0.24f32, glow[0]),
                        (0.50, 0.58, 0.26, glow[1]),
                        (0.82, 0.54, 0.28, glow[2]),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let drift = (phase + (idx as f32) * 2.1).sin() * (bounds.w * 0.07);
                        if let Ok(rb) = self.radial_gradient_brush(
                            (bounds.x + bounds.w * (0.28 + 0.24 * idx as f32) + drift, bounds.y + bounds.h * y_frac),
                            bounds.w * rx_f,
                            bounds.h * ry_f,
                            &[
                                (0.0, c.with_alpha(alpha * 0.55)),
                                (0.55, c.with_alpha(alpha * 0.16)),
                                (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                            ],
                        ) {
                            self.ctx.FillRectangle(&to_rect(bounds), &rb);
                        }
                    }
                }
                AppBackground::CyberGrid => {
                    let horizon = bounds.y + bounds.h * 0.36;
                    if let Ok(hg) = self.linear_gradient_brush(
                        (bounds.x, horizon - 30.0),
                        (bounds.x, bounds.bottom()),
                        &[
                            (0.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
                            (0.32, glow[0].with_alpha(alpha * 0.28)),
                            (1.0, glow[2].with_alpha(alpha * 0.12)),
                        ],
                    ) {
                        self.ctx.FillRectangle(&to_rect(bounds), &hg);
                    }
                    // Perspective horizontal rows
                    let line_col = glow[0].with_alpha(alpha * 0.36);
                    for i in 0..8 {
                        let t = (i as f32 / 7.0).powf(1.55);
                        let ly = horizon + t * (bounds.bottom() - horizon);
                        self.draw_line(bounds.x, ly, bounds.right(), ly, line_col, 0.85);
                    }
                    // Perspective converging vertical lines
                    let vp_x = bounds.x + bounds.w * 0.5;
                    for i in -5..=5 {
                        let bx = vp_x + (i as f32) * (bounds.w * 0.14);
                        let tx = vp_x + (i as f32) * (bounds.w * 0.032);
                        self.draw_line(tx, horizon, bx, bounds.bottom(), glow[1].with_alpha(alpha * 0.30), 0.85);
                    }
                }
                AppBackground::Obsidian => {}
            }

            if let Some(mut p) = layer_params {
                self.ctx.PopLayer();
                std::mem::ManuallyDrop::drop(&mut p.geometricMask);
                std::mem::ManuallyDrop::drop(&mut p.opacityBrush);
            } else {
                self.pop_clip();
            }
        }
    }

    pub fn draw_rounded_bitmap(&self, bmp: &ID2D1Bitmap, dest: Rect, radius: f32) {
        unsafe {
            if let Ok(clip_geom) = self.build_notch_body_geometry(dest, radius, radius) {
                let geom_ref: ID2D1Geometry = clip_geom.cast().unwrap();
                let params = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: to_rect(dest),
                    geometricMask: std::mem::ManuallyDrop::new(Some(geom_ref)),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS1_NONE,
                };
                self.ctx.PushLayer(&params, None);
                ID2D1RenderTarget::DrawBitmap(
                    &self.ctx,
                    bmp,
                    Some(&to_rect(dest)),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
                self.ctx.PopLayer();
                let mut drop_p = params;
                std::mem::ManuallyDrop::drop(&mut drop_p.geometricMask);
                std::mem::ManuallyDrop::drop(&mut drop_p.opacityBrush);
            }
        }
    }

    pub fn push_clip(&self, r: Rect) {
        unsafe {
            self.ctx
                .PushAxisAlignedClip(&to_rect(r), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }

    pub fn pop_clip(&self) {
        unsafe {
            self.ctx.PopAxisAlignedClip();
        }
    }

    /// Saves the current GPU backbuffer (composited on a dark or light backdrop for visibility) to PNG via WIC
    pub fn save_backbuffer_png(&self, out_path: &Path, crop_logical: Option<Rect>) -> Result<()> {
        unsafe {
            let backbuffer: ID3D11Texture2D = self.swap_chain.GetBuffer(0)?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            backbuffer.GetDesc(&mut desc);
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;

            let mut staging: Option<ID3D11Texture2D> = None;
            self.d3d_device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.unwrap();
            self.d3d_ctx.CopyResource(&staging, &backbuffer);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.d3d_ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

            let full_w = desc.Width;
            let full_h = desc.Height;
            let (cx, cy, cw, ch) = if let Some(cr) = crop_logical {
                let x = ((cr.x * self.dpi_scale).floor().max(0.0) as u32).min(full_w.saturating_sub(1));
                let y = ((cr.y * self.dpi_scale).floor().max(0.0) as u32).min(full_h.saturating_sub(1));
                let w = ((cr.w * self.dpi_scale).ceil().max(1.0) as u32).min(full_w - x);
                let h = ((cr.h * self.dpi_scale).ceil().max(1.0) as u32).min(full_h - y);
                (x, y, w, h)
            } else {
                (0, 0, full_w, full_h)
            };

            let mut pixels = vec![0u8; (cw * ch * 4) as usize];
            let src_ptr = mapped.pData as *const u8;
            let row_pitch = mapped.RowPitch as usize;

            // Composite premultiplied BGRA over a clean slate desktop backdrop (#131722) so transparent edges look real
            let bg_b: u32 = 0x22;
            let bg_g: u32 = 0x17;
            let bg_r: u32 = 0x13;
            for row in 0..ch {
                let src_row = src_ptr.add((cy + row) as usize * row_pitch + (cx as usize) * 4);
                let dst_row = &mut pixels[(row * cw * 4) as usize..((row + 1) * cw * 4) as usize];
                for col in 0..cw as usize {
                    let sb = *src_row.add(col * 4) as u32;
                    let sg = *src_row.add(col * 4 + 1) as u32;
                    let sr = *src_row.add(col * 4 + 2) as u32;
                    let sa = *src_row.add(col * 4 + 3) as u32;
                    let inv = 255 - sa;
                    dst_row[col * 4] = (sb + (bg_b * inv) / 255).min(255) as u8;
                    dst_row[col * 4 + 1] = (sg + (bg_g * inv) / 255).min(255) as u8;
                    dst_row[col * 4 + 2] = (sr + (bg_r * inv) / 255).min(255) as u8;
                    dst_row[col * 4 + 3] = 255;
                }
            }
            self.d3d_ctx.Unmap(&staging, 0);

            if let Some(parent) = out_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let stream = wic.CreateStream()?;
            let wide_path = HSTRING::from(out_path.as_os_str());
            stream.InitializeFromFilename(&wide_path, GENERIC_WRITE.0)?;
            let encoder = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let mut frame = None;
            encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
            let frame = frame.unwrap();
            frame.Initialize(None)?;
            frame.SetSize(cw, ch)?;
            let mut fmt = GUID_WICPixelFormat32bppBGRA;
            frame.SetPixelFormat(&mut fmt)?;
            frame.WritePixels(ch, cw * 4, &pixels)?;
            frame.Commit()?;
            encoder.Commit()?;
            Ok(())
        }
    }
}

#[allow(dead_code)]
fn _keep_unused_imports_clean(_: RECT, _: Option<IDWriteTextLayout>, _: D2D1_BRUSH_PROPERTIES) {}
