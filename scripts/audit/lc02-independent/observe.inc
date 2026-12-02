// Read-only, in-process observation on the disposable standalone subject.
// Calibrate the Section type from an owned mapping. Never close enumerated handles.
static HANDLE calibration;
static bool checkpoint(int i) {
    return i == 1 || i == 2 || i == 16 || i == 32 || i == 64 || i == 128 || i == 256;
}
static void observe(const char* phase, int i) {
    if (!checkpoint(i) && i != 0) return;
    std::vector<char> table(1 << 20);
    ULONG used = 0;
    if (query(GetCurrentProcess(), 51, table.data(), (ULONG)table.size(), &used) < 0)
        throw std::runtime_error("handle snapshot failed");
    auto* snapshot = reinterpret_cast<Snapshot*>(table.data());
    ULONG type = 0;
    for (size_t j=0; j<snapshot->count; ++j) {
        if (snapshot->entries[j].value == calibration) type = snapshot->entries[j].type;
    }
    if (!type) throw std::runtime_error("Section calibration missing");
    struct Basic { void* base; ULONG flags; LARGE_INTEGER size; };
    using Info = LONG(NTAPI*)(HANDLE, ULONG, void*, SIZE_T, SIZE_T*);
    static auto info = reinterpret_cast<Info>(GetProcAddress(GetModuleHandleW(L"ntdll"), "NtQuerySection"));
    static auto object = reinterpret_cast<Query>(GetProcAddress(GetModuleHandleW(L"ntdll"), "NtQueryObject"));
    if (!info || !object) throw std::runtime_error("Section observation unsupported");
    unsigned sections=0, anonymous4k=0, unknown=0;
    for (size_t j=0; j<snapshot->count; ++j) {
        auto& entry=snapshot->entries[j];
        if (entry.type != type) continue;
        ++sections;
        Basic basic{};
        SIZE_T len=0;
        if (info(entry.value, 0, &basic, sizeof basic, &len) < 0) {++unknown;continue;}
        if (basic.size.QuadPart != 4096 || !(basic.flags & SEC_COMMIT)) continue;
        alignas(void*) unsigned char name[8192]={};
        if (object(entry.value, 1, name, sizeof name, &used) < 0) {++unknown;continue;}
        USHORT length=0;
        memcpy(&length, name, sizeof length);
        if (!length) ++anonymous4k;
    }
    PROCESS_MEMORY_COUNTERS_EX memory{};
    memory.cb=sizeof memory;
    DWORD handles=0;
    if (!GetProcessMemoryInfo(GetCurrentProcess(), (PROCESS_MEMORY_COUNTERS*)&memory, sizeof memory)
        || !GetProcessHandleCount(GetCurrentProcess(), &handles)) throw std::runtime_error("process counter unavailable");
    printf("OBS %s %d sections=%u anonymous4k=%u unknown=%u handles=%lu private=%zu resident=%zu pagedquota=%zu nonpagedquota=%zu tid=%lu ms=%llu\n",
           phase,i,sections,anonymous4k,unknown,handles,memory.PrivateUsage,memory.WorkingSetSize,
           memory.QuotaPagedPoolUsage,memory.QuotaNonPagedPoolUsage,GetCurrentThreadId(),GetTickCount64());
    fflush(stdout);
}
