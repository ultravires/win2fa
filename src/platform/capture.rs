use windows::Win32::Graphics::Gdi::{
    GetDC, GetDIBits, ReleaseDC, BitBlt, CreateCompatibleDC, CreateCompatibleBitmap,
    SelectObject, DeleteDC, DeleteObject, SRCCOPY, BITMAPINFO, BITMAPINFOHEADER,
    DIB_RGB_COLORS, BI_RGB,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
use windows::Win32::Foundation::HWND;
use anyhow::{Context, Result};
use image::{ImageBuffer, Rgba};

pub fn capture_screen() -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>> {
    unsafe {
        let h_dc_screen = GetDC(HWND::default());
        let width = GetSystemMetrics(SM_CXSCREEN);
        let height = GetSystemMetrics(SM_CYSCREEN);

        let h_dc_mem = CreateCompatibleDC(h_dc_screen);
        let h_bitmap = CreateCompatibleBitmap(h_dc_screen, width, height);
        
        let old_obj = SelectObject(h_dc_mem, h_bitmap);
        
        BitBlt(h_dc_mem, 0, 0, width, height, h_dc_screen, 0, 0, SRCCOPY)
            .ok().context("BitBlt failed")?;
        
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0 as u32,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut buffer: Vec<u8> = vec![0; (width * height * 4) as usize];
        
        GetDIBits(
            h_dc_screen,
            h_bitmap,
            0,
            height as u32,
            Some(buffer.as_mut_ptr() as _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        // Cleanup
        let _ = SelectObject(h_dc_mem, old_obj);
        let _ = DeleteObject(h_bitmap);
        let _ = DeleteDC(h_dc_mem);
        let _ = ReleaseDC(HWND::default(), h_dc_screen);

        // BGRA to RGBA
        for pixel in buffer.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }

        ImageBuffer::from_raw(width as u32, height as u32, buffer)
            .context("Failed to create image buffer")
    }
}
