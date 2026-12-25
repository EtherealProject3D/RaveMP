use gst_video::prelude::*;
use slint::{Rgba8Pixel, SharedPixelBuffer};

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

// Copy the current image only. Respect the decoder's row alignment and release
// each mapped GStreamer buffer before handing the owned pixels to Slint.
pub fn pixels(sample: &gst::Sample) -> Result<Pixels, String> {
    let info = gst_video::VideoInfo::from_caps(sample.caps().ok_or("Missing frame format")?)
        .map_err(|e| e.to_string())?;
    let frame = gst_video::VideoFrameRef::from_buffer_ref_readable(
        sample.buffer().ok_or("Missing video buffer")?,
        &info,
    )
    .map_err(|e| e.to_string())?;
    let stride = frame.plane_stride()[0] as usize;
    let src = frame.plane_data(0).map_err(|e| e.to_string())?;
    let (width, height) = (info.width(), info.height());
    let row = width as usize * 4;
    if stride < row
        || width == 0
        || height == 0
        || stride
            .checked_mul(height as usize)
            .is_none_or(|size| size > src.len())
    {
        return Err("Invalid video plane dimensions".into());
    }
    if stride == row {
        return Ok(Pixels::clone_from_slice(
            &src[..row * height as usize],
            width,
            height,
        ));
    }
    let mut output = Pixels::new(width, height);
    for (from, to) in src
        .chunks_exact(stride)
        .zip(output.make_mut_bytes().chunks_exact_mut(row))
    {
        to.copy_from_slice(&from[..row]);
    }
    Ok(output)
}
