import unittest
from product_policy import request_completions

def event(t,op,pid=8,tid=11,**fields):
    return t,'File',op,pid,tid,dict(Irp=88,**fields)

class ProductRequests(unittest.TestCase):
    def test_create_notification(self):
        static=dict(FileObject=18,FileName='volume-path',CreateOptions=2<<24,ShareAccess=15,IssuingThreadId=11,CreateAttributes=0)
        opened=event(1,12,**static)
        ended=event(2,24,Status=0,ExtraInformation=2)
        named=event(3,30,**static)
        def resolve(seq,ref):
            return request_completions(seq,{8}).get(id(ref[5]))
        self.assertEqual(resolve([opened,ended,named],named),(0,2,[]))
        for field,value in dict(FileObject=19,FileName='other',CreateOptions=0,ShareAccess=1,IssuingThreadId=99,CreateAttributes=64).items():
            changed=event(3,30,**{**static,field:value})
            self.assertIsNone(resolve([opened,ended,changed],changed),field)
        for end in (event(2,24,Status=1,ExtraInformation=2),event(2,24,Status=0,ExtraInformation=1),
                    event(2,24,pid=7,Status=0,ExtraInformation=2),event(2,24,tid=7,Status=0,ExtraInformation=2),
                    event(3,24,Status=0,ExtraInformation=2)):
            self.assertIsNone(resolve([opened,end,named],named))
        self.assertIsNone(resolve([opened,ended,event(2,15),named],named))

    def test_namespace_reuse(self):
        common=dict(FileObject=18,FileKey=100)
        rename=event(10,19,**common)
        path=event(11,27,**common,FilePath='new')
        ended=event(12,24,Status=0,ExtraInformation=0)
        self.assertEqual(request_completions([rename,path,ended],{8})[id(rename[5])][2],[(27,'new')])
        for invalid in (event(11,27,FileObject=18,FileKey=44),event(11,27,pid=9,**common),
                        event(11,27,tid=8,**common),event(10,27,**common),event(11,12,**common)):
            self.assertNotIn(id(rename[5]),request_completions([rename,invalid,ended],{8}))

if __name__=='__main__': unittest.main()
