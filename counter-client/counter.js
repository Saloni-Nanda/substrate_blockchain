const { ApiPromise, WsProvider, Keyring } = require('@polkadot/api');

async function main() {
    const provider = new WsProvider('ws://127.0.0.1:9944');
    const api = await ApiPromise.create({ provider });
    await api.isReady;

    console.log('✅ API connected and metadata loaded.');

    const keyring = new Keyring({ type: 'sr25519' });
    const alice = keyring.addFromUri('//Alice');

    // Read current counter
    let counter = await api.query.counter.counter(alice.address);
    console.log('Current counter:', counter.toString());

    console.log('\nSubmitting increment transaction...');

    // Use a proper subscription
    const unsub = await api.tx.counter.increment().signAndSend(alice, ({ status, events, dispatchError }) => {
        if (status.isInBlock) console.log('📦 Included in block');
        if (status.isFinalized) {
            console.log('✅ Finalized');

            events.forEach(({ event: { section, method, data } }) => {
                console.log(`Event: ${section}.${method}: ${data}`);
            });

            // Read updated counter after finalization
            api.query.counter.counter(alice.address).then(updated => {
                console.log('Updated counter:', updated.toString());
            });

            unsub(); // stop subscription
        }

        if (dispatchError) {
            if (dispatchError.isModule) {
                const decoded = api.registry.findMetaError(dispatchError.asModule);
                console.error(`Error: ${decoded.section}.${decoded.name}: ${decoded.docs.join(' ')}`);
            } else {
                console.error(dispatchError.toString());
            }
        }
    });
}

main().catch(console.error);
