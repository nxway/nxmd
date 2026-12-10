#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <wchar.h>

/* This native helper operates only on the synthetic paths passed by the validator. */
static BOOL write_marker(const wchar_t *path, const char *marker) {
    HANDLE file = CreateFileW(path, GENERIC_WRITE, FILE_SHARE_READ, NULL, CREATE_NEW,
                              FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE) return FALSE;
    DWORD count = 0, size = (DWORD)lstrlenA(marker);
    BOOL ok = WriteFile(file, marker, size, &count, NULL) && count == size && FlushFileBuffers(file);
    return CloseHandle(file) && ok;
}
int wmain(int argc, wchar_t **argv) {
    if (argc != 7) return 2;
    const wchar_t *mode=argv[1], *scratch=argv[2], *final=argv[3], *erasable=argv[4], *regpath=argv[5];
    char marker[80];
    if (!WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, argv[6], -1, marker,
                             sizeof(marker), NULL, NULL)) return 3;
    if (!write_marker(scratch, marker)) return 4;
    if (!MoveFileExW(scratch, final, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) return 5;
    if (!write_marker(erasable, marker) || !DeleteFileW(erasable)) return 6;
    if (!wcscmp(mode,L"allowed")) {
        HKEY key=0;
        DWORD type=0, value=0, size=sizeof(value);
        if (RegOpenKeyExW(HKEY_CURRENT_USER, regpath, 0, KEY_QUERY_VALUE, &key)!=ERROR_SUCCESS) return 9;
        LONG status=RegQueryValueExW(key,L"AllowedReadOnly",NULL,&type,(BYTE*)&value,&size);
        if (RegCloseKey(key)!=ERROR_SUCCESS || status!=ERROR_SUCCESS || type!=REG_DWORD || value!=7243) return 10;
    }
    if (!wcscmp(mode,L"reg-denied")) {
        HKEY key=0;
        if (RegOpenKeyExW(HKEY_CURRENT_USER, regpath, 0, KEY_SET_VALUE, &key)!=ERROR_SUCCESS) return 7;
        LONG status = RegSetValueExW(key,L"QualificationMarker",0,REG_BINARY,
                                     (const BYTE*)marker,(DWORD)lstrlenA(marker));
        if (status==ERROR_SUCCESS)
            status = RegSetValueExW(key,L"DeleteMe",0,REG_BINARY,(const BYTE*)marker,(DWORD)lstrlenA(marker));
        if (status==ERROR_SUCCESS) status = RegDeleteValueW(key,L"DeleteMe");
        if (RegCloseKey(key)!=ERROR_SUCCESS || status!=ERROR_SUCCESS) return 8;
    }
    return 0;
}
