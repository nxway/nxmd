// Calibrate an object-type index on this Windows boot using this observer's
// own ETW registrations. Nothing is injected into the measured process.
#include <windows.h>
#include <evntprov.h>
#include <objbase.h>
#include <cstdio>
#include <map>
#include <stdexcept>
#include <vector>
struct Entry { HANDLE handle; ULONG_PTR refs, pointers; ULONG access, type, attrs, reserved; };
struct Snapshot { ULONG_PTR count, reserved; Entry entries[1]; };
using Query = LONG(NTAPI*)(HANDLE, ULONG, void*, ULONG, ULONG*);
static std::map<ULONG, long> counts() {
    auto query = reinterpret_cast<Query>(GetProcAddress(GetModuleHandleW(L"ntdll"), "NtQueryInformationProcess"));
    std::vector<char> buf(1 << 20);
    ULONG used = 0;
    if (!query || query(GetCurrentProcess(), 51, buf.data(), static_cast<ULONG>(buf.size()), &used) < 0)
        throw std::runtime_error("self handle census unavailable");
    auto table = reinterpret_cast<const Snapshot*>(buf.data());
    std::map<ULONG, long> result;
    for (size_t i = 0; i < table->count; ++i) ++result[table->entries[i].type];
    return result;
}
int main() {
    constexpr int n = 16;
    REGHANDLE providers[n + 1]{};
    auto reg = [](REGHANDLE& h) {
        GUID guid{};
        return SUCCEEDED(CoCreateGuid(&guid)) && EventRegister(&guid, nullptr, nullptr, &h) == ERROR_SUCCESS;
    };
    if (!reg(providers[0])) return 2;
    auto warm = counts();
    for (int i = 1; i <= n; ++i) if (!reg(providers[i])) return 2;
    auto active = counts();
    for (int i = 1; i <= n; ++i) if (EventUnregister(providers[i]) != ERROR_SUCCESS) return 2;
    auto retired = counts();
    if (EventUnregister(providers[0]) != ERROR_SUCCESS) return 2;
    unsigned matches = 0;
    for (auto item : active) {
        printf("type=%lu warm=%ld registered=%ld retired=%ld\n", item.first, warm[item.first], item.second, retired[item.first]);
        if (item.second == warm[item.first]+n && retired[item.first] == warm[item.first]) {
            printf("ETW_registration_type=%lu\n", item.first);
            ++matches;
        }
    }
    printf("calibration_matches=%u\n", matches);
    return 0; // Absence of a unique match is evidence of unavailable attribution.
}
