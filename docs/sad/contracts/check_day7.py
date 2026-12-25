"""Synthetic day-7 state model. Python standard library, no I/O or real channels."""
from dataclasses import dataclass,field
import unittest


@dataclass
class Conversation:
    ws: str
    channel: str
    account: str
    peer: str
    thread: str
    bot: str
    epoch: int=1
    owner: str='bot'
    pending: str=''
    budget: int=100
    group: set=field(default_factory=set)
    delivery: dict=field(default_factory=dict)
    active: bool=True
    events: set=field(default_factory=set)

    def key(self):
        return (self.ws,self.channel,self.account,self.peer,self.thread)

    def receive(self, origin, event):
        if not self.active or self.key()!=origin or event in self.events:
            return None
        self.events.add(event)
        return self.bot

    def reserve(self, amount):
        if amount<=0 or amount>self.budget:
            return False
        self.budget-=amount
        return True

    def propose(self, origin='customer', action='reply'):
        if origin!='customer' or action not in {'reply','price.read'} or self.owner!='bot':
            return None
        return self.key(),self.epoch,action

    def request(self, reason):
        if reason not in ('no_source','asked_for_human','pipeline_alert'):
            return False
        if self.owner!='bot':
            return False
        self.epoch+=1
        self.owner='waiting'
        return True

    def claim(self, member, eligible):
        if self.owner!='waiting' or member not in eligible:
            return False
        self.owner=member
        self.epoch+=1
        return True

    def handback(self, member):
        if member!=self.owner or self.pending:
            return False
        self.owner='bot'
        self.epoch+=1
        return True

    def send(self, draft, action_id):
        if not draft or not self.active or self.owner!='bot' or self.pending:
            return False
        if draft!=(self.key(),self.epoch,'reply') or action_id in self.delivery:
            return False
        self.delivery[action_id]='sending'
        self.pending=action_id
        return True

    def reconcile(self, action_id, status):
        if status not in ('unknown','accepted','failed') or self.pending!=action_id:
            return False
        self.delivery[action_id]=status
        if status!='unknown':
            self.pending=''
        return True

    def internal(self, person, eligible):
        return person in self.group and person in eligible


class DaySeven(unittest.TestCase):
    def setUp(self):
        self.a=Conversation('A','fake','shop','customer-01','T','sales')
        self.b=Conversation('A','fake','service','customer-01','T','care')

    def test_account_and_peer_route(self):
        a,b=self.a,self.b
        self.assertEqual(a.receive(a.key(),'same'),'sales')
        self.assertIsNone(a.receive(a.key(),'same'))
        self.assertIsNone(b.receive(a.key(),'evt'))
        for j in range(5):
            key=list(a.key())
            key[j]='unrelated'
            self.assertIsNone(a.receive(tuple(key),'other'))
        a.active=False
        self.assertIsNone(a.receive(a.key(),'next'))
        self.assertEqual(b.receive(b.key(),'same'),'care')

    def test_budget(self):
        self.assertTrue(self.a.reserve(80))
        self.assertFalse(self.a.reserve(21))
        self.assertTrue(self.a.reserve(20))
        self.assertFalse(self.a.reserve(1))

    def test_handoff_and_stale_draft(self):
        for reason in ('no_source','asked_for_human','pipeline_alert'):
            a=self.a
            prior=a.propose()
            self.assertTrue(a.request(reason))
            self.assertIsNone(a.propose())
            self.assertFalse(a.claim('C',{'A','B'}))
            self.assertTrue(a.claim('A',{'A','B'}))
            self.assertFalse(a.claim('B',{'A','B'}))
            self.assertFalse(a.send(prior,reason))
            self.assertTrue(a.handback('A'))
            self.assertFalse(a.send(prior,reason))

    def test_no_send_from_private_or_group(self):
        a=self.a
        a.group={'P'}
        self.assertTrue(a.internal('P',{'P'}))
        self.assertFalse(a.internal('P',set()))
        self.assertFalse(a.internal('Q',{'P','Q'}))
        for origin in ('group','training','agent_mail'):
            self.assertIsNone(a.propose(origin))
            self.assertFalse(a.send(a.propose(origin),'x'))

    def test_tools(self):
        a=self.a
        self.assertIsNotNone(a.propose(action='price.read'))
        self.assertIsNone(a.propose(action='price.write'))
        self.assertFalse(a.send(a.propose(action='price.read'),'x'))
        self.assertFalse(self.b.send(a.propose(),'x'))

    def test_unknown_then_late_receipt(self):
        a=self.a
        draft=a.propose()
        self.assertTrue(a.send(draft,'A1'))
        self.assertTrue(a.reconcile('A1','unknown'))
        self.assertFalse(a.send(draft,'A1'))
        self.assertFalse(a.send(draft,'A2'))
        self.assertTrue(a.request('asked_for_human'))
        self.assertTrue(a.claim('P',{'P'}))
        self.assertFalse(a.handback('P'))
        self.assertFalse(a.reconcile('wrong','accepted'))
        self.assertTrue(a.reconcile('A1','accepted'))
        self.assertFalse(a.reconcile('A1','accepted'))
        self.assertTrue(a.handback('P'))
        self.assertFalse(a.send(a.propose(),'A1'))


if __name__=='__main__':
    unittest.main(verbosity=2)
