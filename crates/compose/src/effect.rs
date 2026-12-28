//! A Direct2D effect described to the compositor, which builds its own and runs it on the graphics
//! card. From v1's `platform/backdrop.rs`, where it was debugged.
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl};
use windows::UI::Composition::{CompositionBrush, CompositionEffectBrush, CompositionEffectFactory, CompositionEffectSourceParameter, Compositor};
use windows::Win32::Foundation::{E_BOUNDS, E_INVALIDARG};
use windows::Win32::System::WinRT::Graphics::Direct2D::{GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT, IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, h, implement};
use windows_collections::IIterable;

/// What is behind the window, blurred (`blur`: standard deviation in px) and made more vivid
/// (`sat`: 1 leaves it as it is).
pub fn behind(comp: &Compositor, blur: f32, sat: f32) -> Result<CompositionBrush> {
    let brush = comp.CreateEffectFactory(&vivid(blur, sat)?)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), &comp.CreateBackdropBrush()?)?;
    brush.cast()
}

/// A picture ("what") as frosted glass shows it: blurred ("Blur.BlurAmount": standard deviation in px), its colours a little richer,
/// black lifted and white brought down for what is written over it. Where there was only some of it, past the edge of a monitor,
/// there is as if all of it were.
pub fn frost(comp: &Compositor) -> Result<CompositionEffectFactory> {
    let blurred = blurred(3.0)?;
    let (rich, [r, g, b]) = (1.45, [0.2126, 0.7152, 0.0722].map(|v| v * -0.45));
    let vivid = coloured(blurred.cast()?, [[rich + r, r, r], [g, rich + g, g], [b, b, rich + b], [0.0; 3]])?;
    let held = coloured(vivid.cast()?, [[0.7, 0.0, 0.0], [0.0, 0.7, 0.0], [0.0, 0.0, 0.7], [0.07; 3]])?;
    comp.CreateEffectFactoryWithProperties(&held, &moved("Blur.BlurAmount"))
}

/// A picture ("what") through a map of its px to those of who shows it ("Map.TransformMatrix"). (Told inside the effect, a surface
/// is drawn once for all that show it; with a brush each of its own, once for each.)
pub fn bent(comp: &Compositor) -> Result<CompositionEffectFactory> {
    comp.CreateEffectFactoryWithProperties(&mapped("Map", h!("what"))?, &moved("Map.TransformMatrix"))
}

/// A picture called `of` through the map of that name.
fn mapped(name: &'static str, of: &HSTRING) -> Result<IGraphicsEffect> {
    // CLSID_D2D12DAffineTransform: interpolation (linear), border (hard), matrix, sharpness.
    let id = GUID::from_u128(0x6aa97485_6354_4cfc_908c_e4a74f62c96c);
    let matrix = PropertyValue::CreateSingleArray(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0])?.cast()?;
    Ok(Effect { name, moved: Some(("TransformMatrix", 2)), id, props: vec![mode(1)?, mode(1)?, matrix, number(0.0)?], sources: vec![named(of)?] }.into())
}

/// The same, with a map for each colour ("Red", "Map" and "Blue", for `.TransformMatrix`): the edge of a thick glass parts them.
/// And brighter by so much light ("Glow.ExposureValue": 1 is twice as bright), of its own colour.
/// (The picture is given three times, as "red", "what" and "blue": one with a map can be used once.)
pub fn parted(comp: &Compositor) -> Result<CompositionEffectFactory> {
    // (Whole is only the middle one: three wholes would be darker where a clip lets only some of them through.)
    let one = |name, of, own: usize| {
        let mut only = [0.0; 20];
        (only[own * 5], only[19]) = (1.0, if own == 1 { 1.0 } else { 0.0 });
        matrix(mapped(name, of)?.cast()?, &only, 2)
    };
    // CLSID_D2D1Composite, D2D1_COMPOSITE_MODE_PLUS.
    let id = GUID::from_u128(0x48fc9f51_f6ac_48f1_8b58_3b28ac46f76d);
    let sources = vec![one("Red", h!("red"), 0)?.cast()?, one("Map", h!("what"), 1)?.cast()?, one("Blue", h!("blue"), 2)?.cast()?];
    let all: IGraphicsEffect = Effect { name: "", moved: None, id, props: vec![mode(9)?], sources }.into();
    // CLSID_D2D1Exposure, which takes -2 to 2.
    let id = GUID::from_u128(0xb56c8cfa_f634_41ee_bee0_ffa617106004);
    let glow: IGraphicsEffect = Effect { name: "Glow", moved: Some(("ExposureValue", 0)), id, props: vec![number(0.0)?], sources: vec![all.cast()?] }.into();
    let names: Vec<HSTRING> = ["Red.TransformMatrix", "Map.TransformMatrix", "Blue.TransformMatrix", "Glow.ExposureValue"].map(HSTRING::from).into();
    comp.CreateEffectFactoryWithProperties(&glow, &IIterable::from(names))
}

/// The one property that is moved from outside.
fn moved(name: &str) -> IIterable<HSTRING> {
    vec![HSTRING::from(name)].into()
}

/// Each colour as so much of red, green, blue and of all there can be; and whole, however much there was.
fn coloured(what: IGraphicsEffectSource, [r, g, b, one]: [[f32; 3]; 4]) -> Result<IGraphicsEffect> {
    let all = [r, g, b, [0.0; 3], one].iter().zip([0.0, 0.0, 0.0, 0.0, 1.0]).flat_map(|(row, whole)| [row[0], row[1], row[2], whole]).collect::<Vec<f32>>();
    matrix(what, &all, 1)
}

/// `alpha`: 1 for colours that have it in them already, 2 for ones that don't.
fn matrix(what: IGraphicsEffectSource, all: &[f32], alpha: u32) -> Result<IGraphicsEffect> {
    // CLSID_D2D1ColorMatrix: matrix, alpha, clamped.
    let id = GUID::from_u128(0x921f03d6_641c_47df_852d_b4bb6153ae11);
    Ok(Effect { name: "", moved: None, id, props: vec![PropertyValue::CreateSingleArray(all)?.cast()?, mode(alpha)?, PropertyValue::CreateBoolean(true)?.cast()?], sources: vec![what] }.into())
}

/// The same, seen only as far as two masks let it: what is clear in either is clear. Their brushes are "left" and "right".
pub fn behind_masked(comp: &Compositor, blur: f32, sat: f32) -> Result<CompositionEffectBrush> {
    let brush = comp.CreateEffectFactory(&within(vivid(blur, sat)?.cast()?, &[h!("left"), h!("right")])?)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), &comp.CreateBackdropBrush()?)?;
    Ok(brush)
}

/// Anything seen only as far as those two masks let it: a brush given as "what", or all that is in the layer it is
/// the effect of.
pub fn any_masked(comp: &Compositor) -> Result<CompositionEffectBrush> {
    comp.CreateEffectFactory(&within(named(h!("what"))?, &[h!("left"), h!("right")])?)?.CreateBrush()
}

fn number(v: f32) -> Result<IPropertyValue> {
    PropertyValue::CreateSingle(v)?.cast()
}

fn mode(v: u32) -> Result<IPropertyValue> {
    PropertyValue::CreateUInt32(v)?.cast()
}

/// What a brush is given for later, by its name.
fn named(name: &HSTRING) -> Result<IGraphicsEffectSource> {
    CompositionEffectSourceParameter::Create(name)?.cast()
}

fn blurred(blur: f32) -> Result<IGraphicsEffect> {
    // CLSID_D2D1GaussianBlur: deviation, optimization (speed), border (hard).
    let id = GUID::from_u128(0x1feb6d69_2fe6_4ac9_8c58_1d7f93e7a6a5);
    Ok(Effect { name: "Blur", moved: Some(("BlurAmount", 0)), id, props: vec![number(blur)?, mode(0)?, mode(1)?], sources: vec![named(h!("what"))?] }.into())
}

fn vivid(blur: f32, sat: f32) -> Result<IGraphicsEffect> {
    // CLSID_D2D1Saturation, which takes 0 to 2.
    let id = GUID::from_u128(0x5cb2d9cf_327d_459f_a0ce_40c0b2086bf7);
    Ok(Effect { name: "", moved: None, id, props: vec![number(sat.clamp(0.0, 2.0))?], sources: vec![blurred(blur)?.cast()?] }.into())
}

/// `what`, seen as far as all of those let it.
fn within(what: IGraphicsEffectSource, masks: &[&HSTRING]) -> Result<IGraphicsEffect> {
    // CLSID_D2D1Composite, D2D1_COMPOSITE_MODE_DESTINATION_IN: the first one, as much as there is of each of the others.
    let id = GUID::from_u128(0x48fc9f51_f6ac_48f1_8b58_3b28ac46f76d);
    let sources = std::iter::once(Ok(what)).chain(masks.iter().map(|mask| named(mask))).collect::<Result<_>>()?;
    Ok(Effect { name: "", moved: None, id, props: vec![mode(3)?], sources }.into())
}
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Effect {
    /// What it is called, and which of its properties is moved from outside: its name and its place.
    name: &'static str,
    moved: Option<(&'static str, u32)>,
    id: GUID,
    props: Vec<IPropertyValue>,
    sources: Vec<IGraphicsEffectSource>,
}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.into())
    }
    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectSource_Impl for Effect_Impl {}

impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.id)
    }
    fn GetNamedPropertyMapping(&self, name: &PCWSTR, index: *mut u32, mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        let name = unsafe { name.to_string() }?;
        let (_, at) = self.moved.filter(|(own, _)| *own == name).ok_or(E_INVALIDARG)?;
        unsafe { (*index, *mapping) = (at, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT) };
        Ok(())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.props.len() as u32)
    }
    fn GetProperty(&self, i: u32) -> Result<IPropertyValue> {
        self.props.get(i as usize).cloned().ok_or_else(|| E_BOUNDS.into())
    }
    fn GetSource(&self, i: u32) -> Result<IGraphicsEffectSource> {
        self.sources.get(i as usize).cloned().ok_or_else(|| E_BOUNDS.into())
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(self.sources.len() as u32)
    }
}
