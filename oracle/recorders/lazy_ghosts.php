<?php

// PHP 8.4's native lazy ghosts on ODM documents: what
// ReflectionClass::newLazyGhost(), resetAsLazyGhost() and the rest do to an
// object, and how the document manager treats such a document.
//
// Upstream: none

declare(strict_types=1);

namespace Lazy;

use Doctrine\ODM\MongoDB\Configuration;
use Doctrine\ODM\MongoDB\DocumentManager;
use Doctrine\ODM\MongoDB\Mapping\Annotations as ODM;
use Doctrine\ODM\MongoDB\Mapping\Driver\AttributeDriver;
use MongoDB\Client;

require '/oracle/vendor/autoload.php';

#[ODM\Document]
class Doc
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;
    #[ODM\Field(type: 'string')]
    private ?string $name = null;
    #[ODM\Field(type: 'int')]
    public int $count = 5;
    #[ODM\ReferenceOne(targetDocument: self::class, cascade: ['persist'])]
    public ?Doc $ref = null;
    #[ODM\ReferenceMany(targetDocument: self::class)]
    public $many = [];
    public string $unmapped = 'default';

    public function getName(): ?string
    {
        return $this->name;
    }

    public function setName(?string $name): void
    {
        $this->name = $name;
    }
}

#[ODM\Document]
class ReadonlyDoc
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;

    public function __construct(
        #[ODM\Field(type: 'int')]
        public readonly int $prop,
    ) {
    }
}

#[ODM\Document]
final class FinalReadonlyDoc
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;

    public function __construct(
        #[ODM\Field(type: 'int')]
        public readonly int $prop,
    ) {
    }
}

/** The declared properties by their unmangled names, without initialization. */
function raw(object $object): array
{
    $values = [];
    foreach ((array) $object as $key => $value) {
        $name = ($position = strrpos((string) $key, "\0")) === false ? $key : substr($key, $position + 1);
        $values[$name] = is_object($value) ? $value::class : $value;
    }

    return $values;
}

function lazy(object $object): bool
{
    return (new \ReflectionClass($object))->isUninitializedLazyObject($object);
}

function attempt(\Closure $closure): mixed
{
    try {
        return $closure();
    } catch (\Throwable $e) {
        return ['class' => $e::class, 'message' => $e->getMessage()];
    }
}

function doc(int $id, string $name): Doc
{
    $doc = new Doc();
    $doc->id = $id;
    $doc->setName($name);
    $doc->unmapped = 'changed';

    return $doc;
}

$out = [];
$class = new \ReflectionClass(Doc::class);
$initializer = static function (Doc $doc) use (&$calls): void {
    $calls++;
    $doc->id = 9;
    $doc->setName('loaded');
};

// --- the object alone ---

$calls = 0;
$ghost = $class->newLazyGhost($initializer);
$out['new'] = ['lazy' => lazy($ghost), 'raw' => raw($ghost), 'calls' => $calls];
$out['new_read'] = [
    'name' => $ghost->getName(), 'lazy' => lazy($ghost), 'calls' => $calls, 'raw' => raw($ghost),
];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$out['reset'] = ['lazy' => lazy($doc), 'raw' => raw($doc), 'calls' => $calls];
$out['reset_again'] = attempt(static function () use ($class, $doc, $initializer) {
    $class->resetAsLazyGhost($doc, $initializer);

    return 'done';
});
$out['reset_write'] = [
    'count' => $doc->count = 7, 'lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc),
];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$isset = isset($doc->ref);
$out['isset'] = ['isset' => $isset, 'lazy' => lazy($doc), 'calls' => $calls];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$initialized = $class->getProperty('count')->isInitialized($doc);
$out['is_initialized'] = ['initialized' => $initialized, 'lazy' => lazy($doc), 'calls' => $calls];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$value = $class->getProperty('count')->getRawValue($doc);
$out['get_raw_value'] = ['value' => $value, 'lazy' => lazy($doc), 'calls' => $calls];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$class->getProperty('name')->setValue($doc, 'set');
$out['set_value'] = ['name' => $doc->getName(), 'lazy' => lazy($doc), 'calls' => $calls];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
unset($doc->count);
$out['unset'] = ['lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$class->getProperty('id')->setRawValueWithoutLazyInitialization($doc, 3);
$class->getProperty('unmapped')->skipLazyInitialization($doc);
$out['skipped'] = [
    'id' => $doc->id, 'unmapped' => $doc->unmapped, 'lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc),
];
$doc->id = 4;
$out['skipped_write'] = ['lazy' => lazy($doc), 'calls' => $calls, 'id' => $doc->id];
$doc->getName();
$out['skipped_loaded'] = ['lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
foreach ($class->getProperties() as $property) {
    $property->skipLazyInitialization($doc);
}
$out['all_skipped'] = ['lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$class->markLazyObjectAsInitialized($doc);
$out['marked'] = ['lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$same = $class->initializeLazyObject($doc) === $doc;
$class->initializeLazyObject($doc);
$out['initialized'] = ['same' => $same, 'lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, $initializer);
$clone = clone $doc;
$out['cloned'] = ['lazy' => lazy($doc), 'clone_lazy' => lazy($clone), 'calls' => $calls, 'raw' => raw($clone)];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, static function (Doc $doc) use (&$calls): void {
    $calls++;
    $doc->count = 6;
    $doc->setName('partial');
    throw new \RuntimeException('failed');
});
$out['failed'] = [
    'error' => attempt(static fn () => $doc->getName()), 'lazy' => lazy($doc), 'calls' => $calls, 'raw' => raw($doc),
    'again' => attempt(static fn () => $doc->getName()), 'calls_again' => $calls,
];

$calls = 0;
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, static function (Doc $doc) use (&$calls): void {
    $calls++;
    throw new \RuntimeException('failed');
});
$class->getProperty('id')->setRawValueWithoutLazyInitialization($doc, 3);
attempt(static fn () => $doc->getName());
$out['failed_skipped'] = ['lazy' => lazy($doc), 'raw' => raw($doc), 'id' => $doc->id, 'calls' => $calls];

$inside = [];
$doc = doc(1, 'one');
$class->resetAsLazyGhost($doc, static function (Doc $doc) use (&$inside, $class): void {
    $inside = ['lazy' => lazy($doc), 'name' => $doc->getName(), 'count' => $doc->count, 'raw' => raw($doc)];
    $inside['reset'] = attempt(static function () use ($class, $doc) {
        $class->resetAsLazyGhost($doc, static function (): void {
        });

        return 'done';
    });
});
$doc->getName();
$out['inside'] = $inside;

foreach ([ReadonlyDoc::class, FinalReadonlyDoc::class] as $name) {
    $readonly = new \ReflectionClass($name);
    $doc = new $name(1);
    $doc->id = 1;
    $calls = 0;
    $out['readonly'][$readonly->getShortName()] = [
        'reset' => attempt(static function () use ($readonly, $doc, &$calls) {
            $readonly->resetAsLazyGhost($doc, static function (object $doc) use ($readonly, &$calls): void {
                $calls++;
                $readonly->getProperty('prop')->setValue($doc, 2);
            });

            return 'done';
        }),
        'lazy' => lazy($doc),
        'raw' => raw($doc),
        'prop' => attempt(static fn () => $doc->prop),
        'calls' => $calls,
        'id' => attempt(static fn () => $doc->id),
        'calls_after_id' => $calls,
        'lazy_after' => lazy($doc),
        'raw_after' => raw($doc),
    ];
}

// --- with a document manager ---

/** Records the events and the commands. */
class Listener
{
    public array $log = [];

    public function __call(string $name, array $arguments): void
    {
        $args = $arguments[0];
        $document = $args instanceof \Doctrine\ODM\MongoDB\Event\LifecycleEventArgs ? $args->getDocument() : null;
        $this->log[] = $name . ($document === null ? '' : ' ' . (lazy($document) ? 'lazy' : 'initialized'));
    }

    public function take(): array
    {
        $log = $this->log;
        $this->log = [];

        return $log;
    }
}

function manager(bool $native): array
{
    $config = new Configuration();
    $config->setHydratorDir('/tmp');
    $config->setHydratorNamespace('LazyHydrators');
    $config->setAutoGenerateHydratorClasses(Configuration::AUTOGENERATE_EVAL);
    $config->setPersistentCollectionDir('/tmp');
    $config->setPersistentCollectionNamespace('LazyCollections');
    $config->setDefaultDB('lazy_ghosts');
    $config->setMetadataDriverImpl(new AttributeDriver([]));
    $config->setUseNativeLazyObject($native);
    $client = new Client(getenv('MONGODB_URI'), [], ['typeMap' => ['root' => 'array', 'document' => 'array']]);
    $dm = DocumentManager::create($client, $config);
    $listener = new Listener();
    $dm->getEventManager()->addEventListener(
        ['preLoad', 'postLoad', 'preUpdate', 'postUpdate', 'preRemove', 'postRemove', 'documentNotFound'],
        $listener,
    );

    return [$dm, $listener];
}

$out['manager_without_native_lazy_objects'] = attempt(static function () {
    manager(false);

    return 'done';
});

/** Every stored Doc, by its identifier. */
function stored(DocumentManager $dm): array
{
    $documents = [];
    foreach ($dm->getDocumentCollection(Doc::class)->find([], ['sort' => ['_id' => 1]]) as $document) {
        $documents[] = ['_id' => $document['_id'], 'name' => $document['name'] ?? null, 'count' => $document['count'] ?? null];
    }

    return $documents;
}

/** What Foundry's PersistedObjectsTracker does, with its PersistenceManager::autorefresh(). */
function track(DocumentManager $dm, object $object): void
{
    $class = new \ReflectionClass($object);
    $id = $object->id;
    $snapshot = raw($object);
    $class->resetAsLazyGhost($object, static function (object $object) use ($dm, $class, $id, $snapshot): void {
        $set = static function (string $name, mixed $value) use ($class, $object): void {
            $property = $class->getProperty($name);
            if (! $property->isReadOnly() || ! $property->isInitialized($object)) {
                $property->setValue($object, $value);
            }
        };
        try {
            $dm->refresh($object);
            if ($dm->getClassMetadata($object::class)->getIdentifierValues($object)) {
                return;
            }
        } catch (\Throwable) {
        }

        $dm->detach($object);
        $found = $dm->find($object::class, $id);
        if ($found) {
            foreach ($class->getProperties() as $property) {
                $set($property->name, $property->getValue($found));
            }

            return;
        }

        foreach ($snapshot as $name => $value) {
            $set($name, $value);
        }
    });
}

[$dm, $listener] = manager(true);
$uow = $dm->getUnitOfWork();
$metadata = $dm->getClassMetadata(Doc::class);
$collection = $dm->getDocumentCollection(Doc::class);
$update = static fn (int $id, array $set) => $collection->updateOne(['_id' => $id], ['$set' => $set]);
/** Two saved documents; the first one refers to the second when asked. */
$fresh = static function (bool $reference = false) use ($dm, $collection, $listener): array {
    $dm->clear();
    $collection->drop();
    $one = doc(1, 'one');
    $two = doc(2, 'two');
    if ($reference) {
        $one->ref = $two;
    }

    $dm->persist($two);
    $dm->persist($one);
    $dm->flush();
    $listener->take();

    return [$one, $two];
};

// A managed document that became a lazy ghost.
[$one, $two] = $fresh();
track($dm, $one);
$out['managed'] = [
    'lazy' => lazy($one),
    'uninitialized' => $dm->isUninitializedObject($one),
    'contains' => $dm->contains($one),
    'in_identity_map' => $uow->isInIdentityMap($one),
    'state' => $uow->getDocumentState($one),
    'identifier' => $uow->getDocumentIdentifier($one),
    'identifier_value' => $metadata->getIdentifierValue($one),
    'lazy_after' => lazy($one),
    'scheduled_for_insert' => $uow->isScheduledForInsert($one),
];
$dm->persist($one);
$dm->flush();
$out['managed_flush'] = ['lazy' => lazy($one), 'log' => $listener->take(), 'stored' => stored($dm)];
$update(1, ['name' => 'foo']);
$out['managed_read'] = [
    'name' => $one->getName(), 'lazy' => lazy($one), 'contains' => $dm->contains($one), 'raw' => raw($one),
    'log' => $listener->take(),
];
$one->setName('bar');
$dm->flush();
$out['managed_write'] = ['log' => $listener->take(), 'stored' => stored($dm)];

// A change made through the ghost.
[$one] = $fresh();
track($dm, $one);
$update(1, ['count' => 8]);
$one->setName('written');
$dm->flush();
$out['written'] = ['raw' => raw($one), 'log' => $listener->take(), 'stored' => stored($dm)];

// find() and the repository on a lazy managed document.
[$one] = $fresh();
track($dm, $one);
$update(1, ['name' => 'foo']);
$found = $dm->find(Doc::class, 1);
$out['find'] = ['same' => $found === $one, 'lazy' => lazy($one), 'log' => $listener->take()];
$found = $dm->getRepository(Doc::class)->findOneBy(['name' => 'foo']);
$out['find_one_by'] = [
    'same' => $found === $one, 'lazy' => lazy($one), 'raw' => raw($one), 'log' => $listener->take(),
];

// refresh() of the ghost itself.
[$one] = $fresh();
track($dm, $one);
$update(1, ['name' => 'foo']);
$dm->refresh($one);
$out['refresh'] = ['lazy' => lazy($one), 'raw' => raw($one), 'log' => $listener->take()];

// A detached document.
[$one] = $fresh();
track($dm, $one);
$update(1, ['name' => 'foo']);
$dm->clear();
$out['detached'] = [
    'lazy' => lazy($one), 'name' => $one->getName(), 'raw' => raw($one), 'contains' => $dm->contains($one),
    'found' => raw($dm->find(Doc::class, 1)), 'log' => $listener->take(),
];

// A deleted document.
foreach (['managed', 'cleared'] as $case) {
    [$one] = $fresh();
    track($dm, $one);
    $collection->deleteOne(['_id' => 1]);
    if ($case === 'cleared') {
        $dm->clear();
    }

    $out['deleted'][$case] = [
        'name' => $one->getName(), 'raw' => raw($one), 'lazy' => lazy($one), 'contains' => $dm->contains($one),
    ];
}

$listener->take();

// remove() of a ghost.
[$one] = $fresh();
track($dm, $one);
$dm->remove($one);
$out['removed'] = ['lazy' => lazy($one), 'contains' => $dm->contains($one)];
$dm->flush();
$out['removed_flush'] = ['lazy' => lazy($one), 'log' => $listener->take(), 'stored' => stored($dm)];

// detach() of a ghost, and the change set methods.
[$one] = $fresh();
track($dm, $one);
$uow->recomputeSingleDocumentChangeSet($metadata, $one);
$out['recompute'] = ['lazy' => lazy($one), 'change_set' => $uow->getDocumentChangeSet($one)];
$dm->detach($one);
$out['detach'] = ['lazy' => lazy($one), 'contains' => $dm->contains($one)];
[$one] = $fresh();
track($dm, $one);
$uow->computeChangeSet($metadata, $one);
$out['compute'] = ['lazy' => lazy($one), 'change_set' => array_keys($uow->getDocumentChangeSet($one))];

// getFieldValue(), setFieldValue(), getIdentifierValues() and initializeObject().
[$one] = $fresh();
track($dm, $one);
$out['field_value_id'] = ['value' => $metadata->getFieldValue($one, 'id'), 'lazy' => lazy($one)];
$out['identifier_values'] = ['value' => $metadata->getIdentifierValues($one), 'lazy' => lazy($one)];
$out['field_value'] = ['value' => $metadata->getFieldValue($one, 'name'), 'lazy' => lazy($one)];
[$one] = $fresh();
track($dm, $one);
$metadata->setFieldValue($one, 'count', 12);
$out['set_field_value'] = ['lazy' => lazy($one), 'raw' => raw($one)];
[$one] = $fresh();
track($dm, $one);
$dm->initializeObject($one);
$out['initialize_object'] = ['lazy' => lazy($one), 'raw' => raw($one), 'log' => []];
$listener->take();

// Another document that refers to the ghost.
[$one, $two] = $fresh(true);
track($dm, $two);
$one->setName('changed');
$dm->persist($one);
$dm->flush();
$out['referenced'] = ['lazy' => lazy($two), 'log' => $listener->take(), 'stored' => stored($dm)];
track($dm, $one);
$three = doc(3, 'three');
$three->ref = $one;
$dm->persist($three);
$dm->flush();
$out['referenced_by_new'] = ['lazy' => lazy($one), 'log' => $listener->take(), 'stored' => stored($dm)];

// A readonly document.
foreach ([ReadonlyDoc::class, FinalReadonlyDoc::class] as $name) {
    $dm->getDocumentCollection($name)->drop();
    $doc = new $name(1);
    $doc->id = 1;
    $dm->persist($doc);
    $dm->flush();
    track($dm, $doc);
    $lazy = lazy($doc);
    $key = (new \ReflectionClass($name))->getShortName();
    $out['readonly_document'][$key] = [
        'lazy' => $lazy, 'prop' => attempt(static fn () => $doc->prop), 'id' => $doc->id, 'lazy_after' => lazy($doc),
    ];
    track($dm, $doc);
    $found = $dm->getRepository($name)->findAll();
    $out['readonly_document'][$key]['find_all'] = ['same' => $found[0] === $doc, 'lazy' => lazy($doc), 'raw' => raw($doc)];
}

$listener->take();

// --- getReference() ---

$fresh(true);
$dm->clear();
$reference = $dm->getReference(Doc::class, 1);
$out['reference'] = [
    'class' => $reference::class,
    'lazy' => lazy($reference),
    'raw' => raw($reference),
    'id' => $reference->id,
    'unmapped' => $reference->unmapped,
    'contains' => $dm->contains($reference),
    'same' => $dm->getReference(Doc::class, 1) === $reference,
    'lazy_after' => lazy($reference),
    'log' => $listener->take(),
];
$out['reference_read'] = [
    'name' => $reference->getName(), 'lazy' => lazy($reference), 'log' => $listener->take(),
    'ref' => $reference->ref->id, 'ref_lazy' => lazy($reference->ref),
];
$dm->flush();
$out['reference_flush'] = ['ref_lazy' => lazy($reference->ref), 'log' => $listener->take(), 'stored' => stored($dm)];

$dm->clear();
$missing = $dm->getReference(Doc::class, 42);
$out['missing'] = [
    'error' => attempt(static fn () => $missing->getName()),
    'lazy' => lazy($missing),
    'raw' => raw($missing),
    'contains' => $dm->contains($missing),
    'log' => $listener->take(),
    'set' => attempt(static function () use ($missing) {
        $missing->setName('x');
    }),
    'initialize' => attempt(static fn () => $dm->initializeObject($missing)),
    'find' => $dm->find(Doc::class, 42) === $missing,
];
$dm->flush();
$out['missing_flush'] = stored($dm);
$dm->getEventManager()->addEventListener(['documentNotFound'], new class {
    public function documentNotFound($args): void
    {
        $args->disableException();
    }
});
$out['missing_allowed'] = [
    'name' => $missing->getName(), 'lazy' => lazy($missing), 'id' => $missing->id, 'raw' => raw($missing),
];
$listener->take();

// The references of a loaded document, one and many.
$dm->clear();
$one = $dm->find(Doc::class, 1);
$out['reference_one'] = ['lazy' => lazy($one->ref), 'log' => $listener->take()];
$collection->updateOne(['_id' => 1], ['$set' => ['many' => [
    ['$ref' => 'Doc', '$id' => 2], ['$ref' => 'Doc', '$id' => 42], ['$ref' => 'Doc', '$id' => 1],
]]]);
$dm->clear();
$one = $dm->find(Doc::class, 1);
$listener->take();
$many = [];
foreach ($one->many as $key => $element) {
    $many[$key] = ['id' => $element->id, 'lazy' => lazy($element)];
}

$out['reference_many'] = ['elements' => $many, 'log' => $listener->take()];

$dm->getClient()->dropDatabase('lazy_ghosts');

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
