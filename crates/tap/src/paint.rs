//! Backgrounds that XAML's own brushes can't draw: a blur of any size, saturation, grain,
//! and gradients or images on top of them.

use crate::bindings::*;
use crate::{E_FAIL, S_OK, Shared};
use chisel_core::map::{Fill, Paint, Rgba};
use std::cell::RefCell;
use std::ffi::c_void;
use windows_core::{GUID, HRESULT, HSTRING, IUnknown, IUnknownImpl, Interface, implement, interface};
use windows_numerics::Vector2;

pub fn brush(compositor: Compositor, paint: Paint) -> windows_core::Result<XamlCompositionBrushBase> {
    XamlCompositionBrushBase::compose(PaintBrush(Shared(Painter { compositor, paint, surfaces: RefCell::default() })))
}

// Agile = false: XAML only uses a brush on the thread that made it.
#[implement(IXamlCompositionBrushBaseOverrides, Compose = true, Agile = false)]
struct PaintBrush(Shared<Painter>);

struct Painter {
    compositor: Compositor,
    paint: Paint,
    /// Kept while connected, so that images don't unload.
    surfaces: RefCell<Vec<LoadedImageSurface>>,
}

impl IXamlCompositionBrushBaseOverrides_Impl for PaintBrush_Impl {
    fn OnConnected(&self) -> windows_core::Result<()> {
        let base: IXamlCompositionBrushBaseProtected = self.to_interface::<IUnknown>().cast()?;
        if base.CompositionBrush().is_err() {
            base.SetCompositionBrush(&self.0.0.build()?)?;
        }
        Ok(())
    }

    fn OnDisconnected(&self) -> windows_core::Result<()> {
        let base: IXamlCompositionBrushBaseProtected = self.to_interface::<IUnknown>().cast()?;
        if let Ok(brush) = base.CompositionBrush() {
            base.SetCompositionBrush(None)?;
            close(&brush);
        }
        for s in self.0.0.surfaces.take() {
            close(&s);
        }
        Ok(())
    }
}

fn close(object: &impl Interface) {
    if let Ok(c) = object.cast::<IClosable>() {
        _ = c.Close();
    }
}

impl Painter {
    fn build(&self) -> windows_core::Result<CompositionBrush> {
        let c = &self.compositor;
        let p = &self.paint;
        let fill = match &p.fill {
            Fill::Gradient(angle, stops) => Some(self.gradient(*angle, stops)?),
            Fill::Image(url) => {
                let s = LoadedImageSurface::StartLoadFromUri(&Uri::CreateUri(url)?)?;
                Some(self.surface(s, CompositionStretch::UniformToFill)?)
            }
            _ => None,
        };
        if !p.uses_effects() {
            return match (fill, &p.fill) {
                (Some(f), _) => Ok(f),
                (None, Fill::Color([r, g, b, a])) => c.CreateColorBrushWithColor(Color { a: *a, r: *r, g: *g, b: *b })?.cast(),
                _ => c.CreateColorBrush()?.cast(),
            };
        }

        let mut inputs: Vec<(&str, CompositionBrush)> = vec![];
        let mut layers: Vec<IGraphicsEffectSource> = vec![];
        if p.blur > 0.0 || p.saturation != 1.0 {
            inputs.push(("backdrop", c.cast::<ICompositor2>()?.CreateBackdropBrush()?.cast()?));
            let mut behind = input("backdrop")?;
            if p.blur > 0.0 {
                // CSS blur radii are standard deviations too. Hard borders keep the edges opaque.
                let props = vec![Property::Number(p.blur), Property::Choice(1), Property::Choice(1)];
                behind = effect(GAUSSIAN_BLUR, props, vec![behind]);
            }
            if p.saturation != 1.0 {
                behind = effect(SATURATION, vec![Property::Number(p.saturation)], vec![behind]);
            }
            layers.push(behind);
        }
        match (&p.fill, fill) {
            (Fill::Color([r, g, b, a]), _) => {
                let v = [*r, *g, *b, *a].map(|n| n as f32 / 255.0);
                layers.push(effect(FLOOD, vec![Property::Color(v)], vec![]));
            }
            (_, Some(f)) => {
                inputs.push(("fill", f));
                layers.push(input("fill")?);
            }
            _ => {}
        }
        if p.grain > 0.0 {
            let s = LoadedImageSurface::StartLoadFromStream(&stream(&noise(p.grain))?)?;
            inputs.push(("grain", self.surface(s, CompositionStretch::None)?));
            layers.push(effect(BORDER, vec![Property::Choice(1), Property::Choice(1)], vec![input("grain")?]));
        }

        let top = layers.into_iter().reduce(|below, above| effect(COMPOSITE, vec![Property::Choice(0)], vec![below, above]));
        let graph: IGraphicsEffect = top.ok_or(E_FAIL)?.cast()?;
        let brush = c.CreateEffectFactory(&graph)?.CreateBrush()?;
        for (name, source) in &inputs {
            brush.SetSourceParameter(name, source)?;
        }
        brush.cast()
    }

    fn gradient(&self, angle: f32, stops: &[(f32, Rgba)]) -> windows_core::Result<CompositionBrush> {
        let c: ICompositor4 = self.compositor.cast()?;
        let g = c.CreateLinearGradientBrush()?;
        let (sin, cos) = angle.to_radians().sin_cos();
        g.SetStartPoint(Vector2 { x: 0.5 - sin / 2.0, y: 0.5 + cos / 2.0 })?;
        g.SetEndPoint(Vector2 { x: 0.5 + sin / 2.0, y: 0.5 - cos / 2.0 })?;
        let list = g.cast::<CompositionGradientBrush>()?.ColorStops()?.cast::<windows_collections::IVector<CompositionColorGradientStop>>()?;
        for (at, [r, g, b, a]) in stops {
            let color = Color { a: *a, r: *r, g: *g, b: *b };
            list.Append(&c.CreateColorGradientStopWithOffsetAndColor(*at, color)?)?;
        }
        g.cast()
    }

    fn surface(&self, s: LoadedImageSurface, stretch: CompositionStretch) -> windows_core::Result<CompositionBrush> {
        let b = self.compositor.CreateSurfaceBrushWithSurface(&s.cast::<ICompositionSurface>()?)?;
        b.SetStretch(stretch)?;
        self.surfaces.borrow_mut().push(s);
        b.cast()
    }
}

// ---- Effect graph -------------------------------------------------------------------------

const GAUSSIAN_BLUR: GUID = GUID::from_u128(0x1feb6d69_2fe6_4ac9_8c58_1d7f93e7a6a5);
const SATURATION: GUID = GUID::from_u128(0x5cb2d9cf_327d_459f_a0ce_40c0b2086bf7);
const COMPOSITE: GUID = GUID::from_u128(0x48fc9f51_f6ac_48f1_8b58_3b28ac46f76d);
const BORDER: GUID = GUID::from_u128(0x2a2d49c0_4acf_43c7_8c6a_7c4a27874d27);
const FLOOD: GUID = GUID::from_u128(0x61c23c20_ae69_4d8e_94cf_50078df638f2);

enum Property {
    Number(f32),
    Choice(u32),
    Color([f32; 4]),
}

#[interface("2FC57384-A068-44D7-A331-30982FCF7177")]
unsafe trait IGraphicsEffectD2D1Interop: IUnknown {
    unsafe fn GetEffectId(&self, id: *mut GUID) -> HRESULT;
    unsafe fn GetNamedPropertyMapping(&self, name: *const u16, index: *mut u32, mapping: *mut u32) -> HRESULT;
    unsafe fn GetPropertyCount(&self, count: *mut u32) -> HRESULT;
    unsafe fn GetProperty(&self, index: u32, value: *mut *mut c_void) -> HRESULT;
    unsafe fn GetSource(&self, index: u32, source: *mut *mut c_void) -> HRESULT;
    unsafe fn GetSourceCount(&self, count: *mut u32) -> HRESULT;
}

/// One Direct2D effect, described the way the compositor asks for it.
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop, Agile = false)]
struct Effect(Shared<Node>);

struct Node {
    id: GUID,
    properties: Vec<Property>,
    sources: Vec<IGraphicsEffectSource>,
}

fn effect(id: GUID, properties: Vec<Property>, sources: Vec<IGraphicsEffectSource>) -> IGraphicsEffectSource {
    Effect(Shared(Node { id, properties, sources })).into()
}

fn input(name: &str) -> windows_core::Result<IGraphicsEffectSource> {
    CompositionEffectSourceParameter::Create(name)?.cast()
}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> windows_core::Result<HSTRING> {
        Ok(HSTRING::new())
    }
    fn SetName(&self, _: &HSTRING) -> windows_core::Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectSource_Impl for Effect_Impl {}

impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    unsafe fn GetEffectId(&self, id: *mut GUID) -> HRESULT {
        unsafe { *id = self.0.0.id };
        S_OK
    }
    unsafe fn GetNamedPropertyMapping(&self, _: *const u16, _: *mut u32, _: *mut u32) -> HRESULT {
        HRESULT(0x8007_0057_u32 as i32) // E_INVALIDARG: nothing here is animated by name
    }
    unsafe fn GetPropertyCount(&self, count: *mut u32) -> HRESULT {
        unsafe { *count = self.0.0.properties.len() as u32 };
        S_OK
    }
    unsafe fn GetProperty(&self, index: u32, value: *mut *mut c_void) -> HRESULT {
        let made = match self.0.0.properties.get(index as usize) {
            Some(Property::Number(n)) => PropertyValue::CreateSingle(*n),
            Some(Property::Choice(n)) => PropertyValue::CreateUInt32(*n),
            Some(Property::Color(c)) => PropertyValue::CreateSingleArray(c),
            None => Err(E_FAIL.into()),
        };
        match made {
            Ok(v) => unsafe { v.query(&IPropertyValue::IID, value) },
            Err(e) => e.code(),
        }
    }
    unsafe fn GetSource(&self, index: u32, source: *mut *mut c_void) -> HRESULT {
        match self.0.0.sources.get(index as usize) {
            Some(s) => unsafe { s.query(&IGraphicsEffectSource::IID, source) },
            None => E_FAIL,
        }
    }
    unsafe fn GetSourceCount(&self, count: *mut u32) -> HRESULT {
        unsafe { *count = self.0.0.sources.len() as u32 };
        S_OK
    }
}

// ---- Grain --------------------------------------------------------------------------------

fn stream(bytes: &[u8]) -> windows_core::Result<IRandomAccessStream> {
    let s = InMemoryRandomAccessStream::new()?;
    let w = DataWriter::CreateDataWriter(&s.cast::<IOutputStream>()?)?;
    w.WriteBytes(bytes)?;
    // In-memory streams finish at once, so this doesn't hold up the UI thread.
    w.StoreAsync()?.join()?;
    w.DetachStream()?;
    s.Seek(0)?;
    s.cast()
}

/// A tile of black and white specks as a PNG. `amount` is how strongly they show.
#[allow(clippy::same_item_push)]
fn noise(amount: f32) -> Vec<u8> {
    const SIZE: usize = 128;
    let mut seed = 0x2545_f491_u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed >> 8
    };
    let mut raw = Vec::with_capacity(SIZE * (SIZE * 2 + 1));
    for _ in 0..SIZE {
        raw.push(0); // no filter
        for _ in 0..SIZE {
            let r = random();
            raw.push(if r & 1 == 0 { 0 } else { 255 });
            raw.push((((r >> 1) & 255) as f32 * amount) as u8);
        }
    }

    // Stored (uncompressed) deflate keeps this free of dependencies.
    let mut z = vec![0x78, 0x01];
    let count = raw.chunks(0xffff).len();
    for (i, block) in raw.chunks(0xffff).enumerate() {
        let n = block.len() as u16;
        z.push((i + 1 == count) as u8);
        z.extend(n.to_le_bytes());
        z.extend((!n).to_le_bytes());
        z.extend(block);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), x| {
        let a = (a + *x as u32) % 65521;
        (a, (b + a) % 65521)
    });
    z.extend((b << 16 | a).to_be_bytes());

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        png.extend((data.len() as u32).to_be_bytes());
        let body = [kind, data].concat();
        let crc = !body.iter().fold(!0u32, |c, x| (0..8).fold(c ^ *x as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }));
        png.extend(body);
        png.extend(crc.to_be_bytes());
    };
    let size = (SIZE as u32).to_be_bytes();
    chunk(b"IHDR", &[&size[..], &size[..], &[8, 4, 0, 0, 0]].concat()); // 8-bit gray with alpha
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    png
}
