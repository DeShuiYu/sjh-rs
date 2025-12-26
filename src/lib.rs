use std::os::raw::{c_char, c_int};
use std::{slice, str};

#[repr(C)]
pub struct SjSlice {
    pub ptr: *const c_char,
    pub len: usize,
}

#[repr(C)]
pub struct SjSliceArray {
    pub items: *mut SjSlice,
    pub count: c_int,
}

// 从构建脚本中编译的库链接
// 库名称应该与build.rs中.compile()方法的参数一致
#[link(name = "sjhc")]
unsafe extern "C" {
    pub fn parse_json_zero_copy(json_text: *const u8, len: usize) -> SjSliceArray;
    pub fn free_sj_slices(array: SjSliceArray);
}

pub fn parse_json(json_text: &str) -> Vec<&str> {
    let mut vec_str = Vec::new();
    unsafe {
        // 2. 调用 C 函数
        let array = parse_json_zero_copy(json_text.as_ptr(), json_text.len());
        // 3. 将 C 数组转为 Rust 的 SjSlice 切片
        let slices = slice::from_raw_parts(array.items, array.count as usize);
        for s in slices {
            // 4. 将每个 SjSlice 转为 Rust 的 &str
            // 注意：这是零拷贝的，只是创建了一个视图
            let raw_bytes = slice::from_raw_parts(s.ptr as *const u8, s.len);
            if let Ok(text) = str::from_utf8(raw_bytes) {
                vec_str.push(text);
            }
        }
        // 5. 只释放元数据数组，json_data 依然完整
        free_sj_slices(array);
    }
    vec_str
}
