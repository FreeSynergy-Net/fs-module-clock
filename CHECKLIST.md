# Checklist: fs-module-clock

- [ ] Look first: which existing kinds already cover it (calendar events and their alerts, planning, the JSCalendar values moving into fs-types); the clock module extends them and builds nothing twice.
- [ ] Kinds as sheets on the object layer: Alarm (extends the shared alert/event), Timer, Stopwatch, WorldClock (a zone and a label); one Clock module, every action a workflow.
- [ ] Components (fs-kernel-components, one component per value kind): analog clock and digital clock showing a time value in a zone; owner is the components lane, listed there.
- [ ] Alarm delivery through the notification module (sound, message, snooze); never the module itself.
- [ ] Time source: the shared Clock port of fs-types (one 'now'), so tests set the time.
