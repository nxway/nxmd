// Match current-host type identifiers to names. Collect no kernel object paths.
#include <windows.h>
#include <winternl.h>
#include <cstddef>
#include <vector>
#include <cwchar>

struct TypeInfo {
    UNICODE_STRING name;
    ULONG counts[13];
    GENERIC_MAPPING mapping;
    ULONG access;
    BOOLEAN security, maintain;
    UCHAR index, padding;
    ULONG pool, paged, nonpaged;
};
static_assert(sizeof(TypeInfo)==104 && offsetof(TypeInfo, index)==90);
int main() {
    using Query = NTSTATUS (NTAPI *)(HANDLE, ULONG, PVOID, ULONG, PULONG);
    auto query = reinterpret_cast<Query>(GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "NtQueryObject"));
    if (!query) return 1;
    std::vector<unsigned char> data(2*1024*1024);
    ULONG used=0;
    if (query(nullptr,3,data.data(),ULONG(data.size()),&used)<0 || used>data.size() || used<8) return 2;
    auto count = *reinterpret_cast<ULONG*>(data.data());
    if (count < 10 || count > 253) return 3;
    size_t off=8;
    bool seen[256]={};
    for (ULONG i=0;i<count;++i) {
        if (off + sizeof(TypeInfo)>used) return 4;
        auto& info = *reinterpret_cast<const TypeInfo*>(data.data()+off);
        auto& nm=info.name;
        if (!nm.Length || nm.Length%2 || nm.Length>nm.MaximumLength || !info.index || seen[info.index]) return 5;
        if (reinterpret_cast<void*>(data.data()+off+sizeof(TypeInfo))!=nm.Buffer ||
            off + sizeof(TypeInfo)+nm.Length>used) return 6;
        seen[info.index]=true;
        std::wprintf(L"%u %.*ls\n", unsigned(info.index), int(nm.Length/2), nm.Buffer);
        off=(off+sizeof(TypeInfo)+nm.MaximumLength+7)&~size_t(7);
    }
    return 0;
}
