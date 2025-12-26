#define SJ_IMPL
#include "sjhc/sj.h"
#include <stdlib.h>

// 定义切片结构，对应 Rust 的 &str 内存布局
typedef struct {
    const char* ptr;
    size_t len;
} SjSlice;

// 结果容器
typedef struct {
    SjSlice* items;
    int count;
} SjSliceArray;

 SjSliceArray parse_json_zero_copy(const char* json_text, size_t json_len) {
    sj_Reader r = sj_reader((char*)json_text, json_len);
    sj_Value arr = sj_read(&r);
    sj_Value val;

    // 预分配用于存储“元数据”的数组（仅存储指针和长度，不拷贝字符）
    int capacity = 256;
    SjSlice* list = (SjSlice*)malloc(sizeof(SjSlice) * capacity);
    int count = 0;

    while (sj_iter_array(&r, arr, &val) && count < capacity) {
        // 核心：只记录位置，不拷贝数据
        list[count].ptr = val.start;
        list[count].len = (size_t)(val.end - val.start);
        count++;
    }

    SjSliceArray result = {list, count};
    return result;
}

// 修复指针类型转换警告
void free_sj_slices(SjSliceArray array) {
    free(array.items);
}