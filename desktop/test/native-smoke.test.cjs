const test = require('node:test');
const assert = require('node:assert/strict');
const native = require('../numi-module/index.node');

test('native engine calculates before the network refresh starts', async () => {
  const model = native.numi_model_new();
  const output = await native.numi_model_calc.call(model, JSON.stringify({
    input: ['2 meters in cm', '1 Hz in s'],
    options: { precision: 2 },
  }));
  assert.deepEqual(JSON.parse(output).result.map(line => line.value), ['200 cm', '1 s']);
});

test('invalid arithmetic leaves other rows and subsequent calculations usable', async () => {
  const model = native.numi_model_new();
  const calculate = async input => {
    const output = await native.numi_model_calc.call(model, JSON.stringify({ input }));
    return JSON.parse(output).result.map(line => line.value);
  };
  assert.deepEqual(
    await calculate(['1/0', '5 mod 0', 'ln(0)', '50 as a % of 0', '9+1/0', 'x = 1/0', 'x + 4', '2+2']),
    [null, null, null, null, null, null, null, '4'],
  );
  assert.deepEqual(await calculate(['8/2']), ['4']);
});
