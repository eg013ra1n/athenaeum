import { describe, expect, it } from 'vitest';
import { angularDistance, parseDec, parseRa } from './ObjectsFilterPanel';

const RA_M45 = (3 + 47 / 60 + 24 / 3600) * 15; // 56.85
const DEC_M45 = 24 + 7 / 60;

describe('parseRa', () => {
  it.each([
    ['03:47:24.0', RA_M45], // as frames_set.objctra stores it
    ['03 47 24', RA_M45],
    ['  03:47:24.0  ', RA_M45],
    ['3h47m24s', RA_M45],
    ['03h 47m 24.0s', RA_M45],
    ['RA 03:47:24', RA_M45],
    ['12:30', 187.5],
    ['12 30', 187.5],
    ['12h30m', 187.5],
    ['00:00:00.0', 0],
  ])('reads "%s" as hours', (text, degrees) => {
    expect(parseRa(text)).toBeCloseTo(degrees, 9);
  });

  it.each([
    ['180', 180],
    [' 56.85 ', 56.85],
    ['+56.85', 56.85],
    ['.5', 0.5],
    ['56.85°', 56.85],
    ['56.85 deg', 56.85],
    ['0', 0],
    ['360', 360],
  ])('reads the single number "%s" as degrees', (text, degrees) => {
    expect(parseRa(text)).toBe(degrees);
  });

  it('reads seconds of 60.0 as the next minute', () => {
    expect(parseRa('03:47:60.0')).toBeCloseTo(parseRa('03:48:00.0')!, 9);
    expect(parseRa('23:59:60.0')).toBeCloseTo(360, 9);
  });

  it.each([
    '', '   ', 'abc', 'M 42', '180abc', '12h', '03:', '03:47:24.0 abc', '03:47:24:10', '05:35:17 -05:23:28',
    '-1', '361', '-03:47:24', '24:00:00', '03:60:00', '03:47:60.1', '12:60',
  ])('refuses "%s"', (text) => {
    expect(parseRa(text)).toBeNull();
  });
});

describe('parseDec', () => {
  it.each([
    ['+24:07:00.0', DEC_M45], // as frames_set.objctdec stores it
    ['24 07 00', DEC_M45],
    ['  +24:07:00.0  ', DEC_M45],
    ['+24d07m00s', DEC_M45],
    ['+24° 07\' 00.0"', DEC_M45],
    ['Dec +24:07:00', DEC_M45],
    ['-45:30:00', -45.5],
    ['-45:30', -45.5],
    ["-45°30'", -45.5],
    ['-45d30m', -45.5],
    ['+90:00:00.0', 90],
    ['-90:00:00.0', -90],
  ])('reads "%s" as degrees, minutes and seconds', (text, degrees) => {
    expect(parseDec(text)).toBeCloseTo(degrees, 9);
  });

  it('keeps the sign between 0 and -1 degree', () => {
    expect(parseDec('-00:30:00')).toBeCloseTo(-0.5, 9);
    expect(parseDec('-00:30')).toBeCloseTo(-0.5, 9);
    expect(parseDec('+00:30:00')).toBeCloseTo(0.5, 9);
  });

  it.each([
    ['-45', -45],
    [' +24.1167 ', 24.1167],
    ['-0.5', -0.5],
    ['-45°', -45],
    ['0', 0],
    ['90', 90],
  ])('reads the single number "%s" as degrees', (text, degrees) => {
    expect(parseDec(text)).toBe(degrees);
  });

  it('reads seconds of 60.0 as the next minute', () => {
    expect(parseDec('+24:06:60.0')).toBeCloseTo(DEC_M45, 9);
    expect(parseDec('-00:59:60.0')).toBeCloseTo(-1, 9);
    expect(parseDec('+89:59:60.0')).toBeCloseTo(90, 9);
  });

  it.each([
    '', '   ', 'abc', '45abc', '+24:', '+24:07:00.0 abc', '+24:07:00:10',
    '91', '-90.5', '91:00:00', '90:30:00', '-90:00:01', '90:30', '24:60:00', '24:07:60.1', '24:60',
  ])('refuses "%s"', (text) => {
    expect(parseDec(text)).toBeNull();
  });
});

describe('distance between two stored positions', () => {
  const distance = (a: [string, string], b: [string, string]) =>
    angularDistance(parseRa(a[0])!, parseDec(a[1])!, parseRa(b[0])!, parseDec(b[1])!);

  it('is small across 0h', () => {
    expect(distance(['23:59:00.0', '+00:00:00.0'], ['00:01:00.0', '+00:00:00.0'])).toBeCloseTo(0.5, 9);
    expect(distance(['23:59:60.0', '+60:00:00.0'], ['00:00:00.0', '+60:00:00.0'])).toBeCloseTo(0, 9);
  });

  it('counts an hour of RA as 15 degrees on the equator and less toward the pole', () => {
    expect(distance(['05:00:00.0', '+00:00:00.0'], ['06:00:00.0', '+00:00:00.0'])).toBeCloseTo(15, 9);
    expect(distance(['05:00:00.0', '+60:00:00.0'], ['06:00:00.0', '+60:00:00.0'])).toBeCloseTo(7.4836, 3);
  });
});
