import json
d=json.load(open('derived.json'))
def table(title,rows,keys,head):
 print('\n### '+title+'\n')
 print('| '+' | '.join(head.split(','))+' |')
 print('|'+'|'.join(['---']+['---:' for _ in keys.split()[1:]])+'|')
 for r in rows:
  print('| '+' | '.join(f"{r.get(k):.2f}" if isinstance(r.get(k),float) else str(r.get(k,'–')) for k in keys.split())+' |')
table('Archived workloads, milliseconds',[x for x in d if not x['instrumented'] and x['label']!='to-large'],'role label lead_ms session_ms inclusive_ms complete_model_ms input_after_ms input_to_rename_ms input_to_hidden_ms idle_to_rename_ms idle_to_visible_ms ping_timeout ping_ok','Build,Exit A,Lead,Mount write,Sum,E ready,Key sent,Key → write,Key → hidden,Idle → write,Idle → shown,Missed,Answered')
table('Return to large A, milliseconds',[x for x in d if x['label']=='to-large'],'role session_ms visible_model_ms first_large_frame join_ms','Build,Mount write,E first model,First Probe ink,Diagnostic join')
dx=[x for x in d if x['instrumented'] and x['label']!='to-large']
table('Phase attribution in instrumented processes, milliseconds',dx,'role phase resolve_ms assign_ms join_ms destination_worker_ms ui_observation_ms identity_ms restore_ms encode_ms sync_ms persist_ms callback_to_done_ms','Build,Old scan,Resolve,Assign,Join,B worker,B UI,E identity,E restore,Encode,Sync,Persist,Done')
table('Old worker overlap and input in instrumented processes, milliseconds',dx,'role phase old_listing_before_callback_ms entries_to_sort_ms sort_ms join_during_listing_ms join_during_sort_ms join_tail_ms send_to_handler_ms handler_after_join_ms','Build,Old scan,Already listing,Full listing,Full sort,Join listing,Join sorting,Join remainder,Key → handler,After join')
