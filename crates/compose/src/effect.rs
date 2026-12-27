//! A Direct2D effect described to the compositor, which builds its own and runs it on the graphics
//! card. From v1's `platform/backdrop.rs`, where it was debugged.
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl};
use windows::UI::Composition::{CompositionBrush, CompositionEffectBrush, CompositionEffectSourceParameter, Compositor};
use windows::Win32::Foundation::{E_BOUNDS, E_INVALIDARG};
use windows::Win32::System::WinRT::Graphics::Direct2D::{GRAPHICS_EFFECT_PROPERTY_MAPPING, IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, h, implement};

/// What is behind the window, blurred (`blur`: standard deviation in px) and made more vivid
/// (`sat`: 1 leaves it as it is).
pub fn behind(comp: &Compositor, blur: f32, sat: f32) -> Result<CompositionBrush> {
    let brush = comp.CreateEffectFactory(&vivid(blur, sat)?)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), &comp.CreateBackdropBrush()?)?;
    brush.cast()
}

/// That brush, blurred and more vivid.
#[cfg(test)]
pub fn of(comp: &Compositor, what: &CompositionBrush, blur: f32, sat: f32) -> Result<CompositionBrush> {
    let brush = comp.CreateEffectFactory(&vivid(blur, sat)?)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), what)?;
    brush.cast()
}

/// That picture through a map of its px to those of who shows it. (Told inside the effect, a surface is drawn once for all
/// that show it; with a brush each of its own, once for each.)
#[cfg(test)]
pub fn bent(comp: &Compositor, what: &CompositionBrush, m: [f32; 6]) -> Result<CompositionBrush> {
    // CLSID_D2D12DAffineTransform: interpolation (linear), border (hard), matrix, sharpness.
    let id = GUID::from_u128(0x6aa97485_6354_4cfc_908c_e4a74f62c96c);
    let matrix = PropertyValue::CreateSingleArray(&m)?.cast()?;
    let effect: IGraphicsEffect = Effect { id, props: vec![mode(1)?, mode(1)?, matrix, number(0.0)?], sources: vec![named(h!("what"))?] }.into();
    let brush = comp.CreateEffectFactory(&effect)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), what)?;
    brush.cast()
}

/// The same, seen only as far as two masks let it: what is clear in either is clear. Their brushes are "left" and "right".
pub fn behind_masked(comp: &Compositor, blur: f32, sat: f32) -> Result<CompositionEffectBrush> {
    let brush = comp.CreateEffectFactory(&masked(vivid(blur, sat)?.cast()?)?)?.CreateBrush()?;
    brush.SetSourceParameter(h!("what"), &comp.CreateBackdropBrush()?)?;
    Ok(brush)
}

/// Anything seen only as far as those two masks let it: a brush given as "what", or all that is in the layer it is
/// the effect of.
pub fn any_masked(comp: &Compositor) -> Result<CompositionEffectBrush> {
    comp.CreateEffectFactory(&masked(named(h!("what"))?)?)?.CreateBrush()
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

fn vivid(blur: f32, sat: f32) -> Result<IGraphicsEffect> {
    // CLSID_D2D1GaussianBlur: deviation, optimization (speed), border (hard).
    let id = GUID::from_u128(0x1feb6d69_2fe6_4ac9_8c58_1d7f93e7a6a5);
    let blurred: IGraphicsEffect = Effect { id, props: vec![number(blur)?, mode(0)?, mode(1)?], sources: vec![named(h!("what"))?] }.into();
    // CLSID_D2D1Saturation, which takes 0 to 2.
    let id = GUID::from_u128(0x5cb2d9cf_327d_459f_a0ce_40c0b2086bf7);
    Ok(Effect { id, props: vec![number(sat.clamp(0.0, 2.0))?], sources: vec![blurred.cast()?] }.into())
}

fn masked(what: IGraphicsEffectSource) -> Result<IGraphicsEffect> {
    // CLSID_D2D1Composite, D2D1_COMPOSITE_MODE_DESTINATION_IN: the first one, as much as there is of each of the others.
    let id = GUID::from_u128(0x48fc9f51_f6ac_48f1_8b58_3b28ac46f76d);
    Ok(Effect { id, props: vec![mode(3)?], sources: vec![what, named(h!("left"))?, named(h!("right"))?] }.into())
}
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Effect {
    id: GUID,
    props: Vec<IPropertyValue>,
    sources: Vec<IGraphicsEffectSource>,
}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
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
    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        Err(E_INVALIDARG.into())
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
