fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=sjhc/sj.h");
    println!("cargo::rerun-if-changed=binding.c");
    // 尝试添加一些调试信息

    cc::Build::new()
        // .file("binding.c") // 指向 .c 文件
        .file("binding.c")
        .include("sjhc") // 包含头文件目录
        .flag("-mmacosx-version-min=13.0")
        .compile("sjhc"); // 编译成 libsjhc.a
}
