## What is not tested

- Graphics cards from Nvidia and Intel:
  nobody has run the program on a computer with one.
  An Intel card gets no memory graph,
  because the only number at hand is what this program itself has allocated.
- What drawing costs on a real graphics card is not measured.
- X11:
  the automatic tests run on Wayland only.
- Used space of ZFS pools has no automatic test against a real pool,
  because the computers that run the tests have none.
  The tests cover the parts around the question to the kernel,
  and the number was compared with `zfs list` by hand on one pool.
- The automatic window test draws with Mesa's software driver,
  because the computers that run it have no graphics card.
  It cannot find a fault that only a real card or its driver has.
- Fans and ZFS's cache were not compared with another program.
