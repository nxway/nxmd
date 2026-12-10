#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <evntrace.h>
#include <stdio.h>
#include <wchar.h>

/* Own a handle returned by StartTraceW. Never attach to or control a pre-existing logger. */
struct trace_config {
    EVENT_TRACE_PROPERTIES props;
    wchar_t name[128];
    wchar_t path[1024];
};
static struct trace_config trace;
int wmain(int argc, wchar_t **argv) {
    if (argc != 2 || wcscpy_s(trace.path, sizeof(trace.path) / sizeof(trace.path[0]), argv[1])) return 2;
    if (wcscpy_s(trace.name, sizeof(trace.name) / sizeof(trace.name[0]), KERNEL_LOGGER_NAMEW)) return 3;
    EVENT_TRACE_PROPERTIES *p = &trace.props;
    const GUID kernel = {0x9e814aad,0x3204,0x11d2,{0x9a,0x82,0x00,0x60,0x08,0xa8,0x69,0x39}};
    p->Wnode.Guid = kernel;
    p->Wnode.BufferSize = sizeof(trace);
    p->Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    p->Wnode.ClientContext = 1; /* Performance counter clock. */
    p->BufferSize = 256;
    p->MinimumBuffers = 64;
    p->MaximumBuffers = 256;
    p->FlushTimer = 1;
    p->LogFileMode = EVENT_TRACE_FILE_MODE_SEQUENTIAL;
    p->EnableFlags = EVENT_TRACE_FLAG_PROCESS | EVENT_TRACE_FLAG_THREAD |
                     EVENT_TRACE_FLAG_DISK_IO | EVENT_TRACE_FLAG_DISK_FILE_IO |
                     EVENT_TRACE_FLAG_DISK_IO_INIT | EVENT_TRACE_FLAG_FILE_IO |
                     EVENT_TRACE_FLAG_FILE_IO_INIT | EVENT_TRACE_FLAG_REGISTRY;
    p->LoggerNameOffset = (ULONG)FIELD_OFFSET(struct trace_config, name);
    p->LogFileNameOffset = (ULONG)FIELD_OFFSET(struct trace_config, path);
    TRACEHANDLE session = 0;
    ULONG status = StartTraceW(&session, trace.name, p);
    printf("start=%lu\n", status);
    fflush(stdout);
    if (status != ERROR_SUCCESS) return 4;
    (void)getchar(); /* EOF from the owning harness also stops this session. */
    status = ControlTraceW(session, NULL, p, EVENT_TRACE_CONTROL_STOP);
    printf("stop=%lu eventsLost=%lu logBuffersLost=%lu realtimeBuffersLost=%lu buffersWritten=%lu\n",
           status, p->EventsLost, p->LogBuffersLost, p->RealTimeBuffersLost, p->BuffersWritten);
    return status == ERROR_SUCCESS && !p->EventsLost && !p->LogBuffersLost && !p->RealTimeBuffersLost ? 0 : 5;
}
