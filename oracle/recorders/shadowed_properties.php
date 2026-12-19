<?php

// A class and its parent that both declare a private property of the same
// name: PHP keeps a value for each. What the (array) cast, reflection, lazy
// ghosts, hydration, the clone of an embedded document and the unit of
// work's change detection do with them.
//
// Upstream: none

declare(strict_types=1);

namespace Shadow;

use Doctrine\ODM\MongoDB\Configuration;
use Doctrine\ODM\MongoDB\DocumentManager;
use Doctrine\ODM\MongoDB\Mapping\Annotations as ODM;
use Doctrine\ODM\MongoDB\Mapping\Driver\AttributeDriver;
use MongoDB\Client;

require '/oracle/vendor/autoload.php';

/** The parent's property is mapped, the child's is not. */
#[ODM\MappedSuperclass]
class Base
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    private ?int $id = null;
    #[ODM\Field(name: 'base_secret', type: 'string')]
    private ?string $secret = 'base default';
    #[ODM\Field(type: 'int')]
    private int $code;
}

#[ODM\Document(collection: 'child')]
class Child extends Base
{
    private ?string $secret = 'child default';
    private int $code;
    #[ODM\Field(type: 'string')]
    public ?string $name = null;
}

/** The identifier is the parent's, and the child has one of its own. */
#[ODM\Document(collection: 'id_child')]
class IdChild extends Base
{
    private ?int $id = 7;
}

/** The child's property is mapped, the parent's is not. */
class PlainBase
{
    private ?string $secret = 'base default';
}

#[ODM\Document(collection: 'mapped_child')]
class MappedChild extends PlainBase
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;
    #[ODM\Field(type: 'string')]
    private ?string $secret = 'child default';
}

/** Both are mapped. */
#[ODM\Document(collection: 'both')]
class Both extends Base
{
    #[ODM\Field(name: 'child_secret', type: 'string')]
    private ?string $secret = 'child default';
}

#[ODM\EmbeddedDocument]
class Embedded extends PlainBase
{
    #[ODM\Field(type: 'string')]
    private ?string $secret = 'child default';
}

#[ODM\Document(collection: 'owner')]
class Owner
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;
    #[ODM\EmbedOne(targetDocument: Embedded::class)]
    public ?Embedded $embedded = null;
}

#[ODM\EmbeddedDocument]
class Cloned
{
    public static int $clones = 0;

    #[ODM\Field(type: 'string')]
    public ?string $name = null;

    public function __clone()
    {
        self::$clones++;
        $this->name .= ' cloned';
    }
}

#[ODM\Document(collection: 'clone_owner')]
class CloneOwner
{
    #[ODM\Id(type: 'int', strategy: 'NONE')]
    public ?int $id = null;
    #[ODM\EmbedOne(targetDocument: Cloned::class)]
    public ?Cloned $embedded = null;
}

class Middle extends PlainBase
{
    private ?string $secret = 'middle default';
}

class Leaf extends Middle
{
}

class PublicChild extends PlainBase
{
    public ?string $secret = 'child default';
}

class ReadonlyBase
{
    private readonly int $prop;
}

class ReadonlyChild extends ReadonlyBase
{
    private readonly int $prop;
}

/** `(array) $object`, its keys in order. */
function raw(object $object): array
{
    $values = (array) $object;
    ksort($values, SORT_STRING);

    return $values;
}

function property(string $class, string $name): \ReflectionProperty
{
    return new \ReflectionProperty(__NAMESPACE__ . '\\' . $class, $name);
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

$out = [];

// --- (array) and reflection ---

foreach (['Child', 'MappedChild', 'Middle', 'Leaf', 'PublicChild', 'ReadonlyChild'] as $class) {
    $out['new'][$class] = raw(new (__NAMESPACE__ . '\\' . $class)());
}

foreach (['Child', 'Leaf', 'PublicChild'] as $class) {
    $out['declaring'][$class] = attempt(static fn () => property($class, 'secret')->class);
}

$child = new Child();
property('Base', 'secret')->setValue($child, 'base');
$out['set_base'] = raw($child);
property('Child', 'secret')->setValue($child, 'child');
$out['set_child'] = raw($child);
$out['get'] = [
    'base' => property('Base', 'secret')->getValue($child),
    'child' => property('Child', 'secret')->getValue($child),
];
property('Base', 'code')->setValue($child, 1);
$out['typed'] = [
    'base' => property('Base', 'code')->isInitialized($child),
    'child' => property('Child', 'code')->isInitialized($child),
    'base_value' => attempt(static fn () => property('Base', 'code')->getValue($child)),
    'child_value' => attempt(static fn () => property('Child', 'code')->getValue($child)),
    'raw' => raw($child),
];
(static function () use ($child): void {
    unset($child->secret);
})->bindTo(null, Base::class)();
$out['unset_base'] = raw($child);
$out['clone'] = raw(clone $child);

$readonly = new ReadonlyChild();
property('ReadonlyBase', 'prop')->setValue($readonly, 1);
$out['readonly'] = [
    'raw' => raw($readonly),
    'child' => attempt(static fn () => property('ReadonlyChild', 'prop')->setValue($readonly, 2)),
    'base_again' => attempt(static fn () => property('ReadonlyBase', 'prop')->setValue($readonly, 3)),
    'child_again' => attempt(static fn () => property('ReadonlyChild', 'prop')->setValue($readonly, 4)),
    'raw_after' => raw($readonly),
];

// --- lazy ghosts ---

$initializer = static function (Child $child): void {
    property('Base', 'secret')->setValue($child, 'loaded base');
};
$ghost = new Child();
(new \ReflectionClass(Child::class))->resetAsLazyGhost($ghost, $initializer);
$out['ghost'] = ['lazy' => lazy($ghost), 'raw' => raw($ghost)];
property('Child', 'secret')->setRawValueWithoutLazyInitialization($ghost, 'raw child');
$out['ghost_raw_child'] = ['lazy' => lazy($ghost), 'raw' => raw($ghost)];
$out['ghost_read_child'] = [
    'value' => property('Child', 'secret')->getValue($ghost), 'lazy' => lazy($ghost),
];
$out['ghost_read_base'] = [
    'value' => property('Base', 'secret')->getValue($ghost), 'lazy' => lazy($ghost), 'raw' => raw($ghost),
];

$ghost = new Child();
(new \ReflectionClass(Child::class))->resetAsLazyGhost($ghost, $initializer);
(new \ReflectionClass(Child::class))->markLazyObjectAsInitialized($ghost);
$out['ghost_marked'] = raw($ghost);

// --- the document manager ---

$config = new Configuration();
$config->setHydratorDir('/tmp');
$config->setHydratorNamespace('ShadowHydrators');
$config->setAutoGenerateHydratorClasses(Configuration::AUTOGENERATE_EVAL);
$config->setPersistentCollectionDir('/tmp');
$config->setPersistentCollectionNamespace('ShadowCollections');
$config->setDefaultDB('shadowed_properties');
$config->setMetadataDriverImpl(new AttributeDriver([]));
$config->setUseNativeLazyObject(true);
$client = new Client(getenv('MONGODB_URI'), [], ['typeMap' => ['root' => 'array', 'document' => 'array']]);
$dm = DocumentManager::create($client, $config);

$fields = static fn (string $class): array => array_map(
    static fn (string $field): string => $dm->getClassMetadata($class)->getFieldMapping($field)['name'],
    $dm->getClassMetadata($class)->getFieldNames(),
);
$out['fields'] = [
    'Child' => $fields(Child::class),
    'MappedChild' => $fields(MappedChild::class),
    'Both' => attempt(static fn () => $fields(Both::class)),
];
$rows = static fn (string $class): array => $dm->getDocumentCollection($class)->find()->toArray();
$changes = static function (object $document) use ($dm): array {
    $dm->getUnitOfWork()->computeChangeSets();

    return $dm->getUnitOfWork()->getDocumentChangeSet($document);
};

$child = new Child();
property('Base', 'id')->setValue($child, 1);
property('Base', 'code')->setValue($child, 10);
property('Child', 'code')->setValue($child, 20);
property('Base', 'secret')->setValue($child, 'base');
property('Child', 'secret')->setValue($child, 'child');
$dm->persist($child);
$dm->flush();
$out['child_stored'] = $rows(Child::class);
property('Child', 'secret')->setValue($child, 'child changed');
$out['child_change'] = $changes($child);
property('Base', 'secret')->setValue($child, 'base changed');
$out['base_change'] = $changes($child);
$dm->flush();
$out['base_stored'] = $rows(Child::class);
$dm->clear();
$found = $dm->find(Child::class, 1);
$out['child_found'] = raw($found);
$metadata = $dm->getClassMetadata(Child::class);
$out['child_field'] = [
    'get' => $metadata->getFieldValue($found, 'secret'),
    'set' => attempt(static function () use ($metadata, $found): array {
        $metadata->setFieldValue($found, 'secret', 'field');

        return raw($found);
    }),
];
$dm->refresh($found);
$out['child_refreshed'] = raw($found);
$dm->clear();
$reference = $dm->getReference(Child::class, 1);
$out['reference'] = ['lazy' => lazy($reference), 'raw' => raw($reference)];
$out['reference_read'] = [
    'child' => property('Child', 'secret')->getValue($reference),
    'base' => property('Base', 'secret')->getValue($reference),
    'lazy' => lazy($reference),
    'raw' => raw($reference),
];
$reference = $dm->getReference(IdChild::class, 1);
$out['id_reference'] = ['lazy' => lazy($reference), 'raw' => raw($reference)];

$mapped = new MappedChild();
$mapped->id = 1;
property('PlainBase', 'secret')->setValue($mapped, 'base');
property('MappedChild', 'secret')->setValue($mapped, 'child');
$dm->persist($mapped);
$dm->flush();
$out['mapped_stored'] = $rows(MappedChild::class);
property('PlainBase', 'secret')->setValue($mapped, 'base changed');
$out['mapped_base_change'] = $changes($mapped);
property('MappedChild', 'secret')->setValue($mapped, 'child changed');
$out['mapped_child_change'] = $changes($mapped);
$dm->flush();
$dm->clear();
$out['mapped_found'] = raw($dm->find(MappedChild::class, 1));

// An embedded document of two owners: the second gets a clone.
$embedded = new Embedded();
property('PlainBase', 'secret')->setValue($embedded, 'base');
property('Embedded', 'secret')->setValue($embedded, 'child');
$owners = [];
foreach ([1, 2] as $id) {
    $owner = new Owner();
    $owner->id = $id;
    $owner->embedded = $embedded;
    $dm->persist($owner);
    $owners[] = $owner;
}
$dm->flush();
$out['embedded'] = array_map(
    static fn (Owner $owner): array => [
        'same' => $owner->embedded === $embedded,
        'raw' => raw($owner->embedded),
    ],
    $owners,
);

// The same, with a __clone().
$embedded = new Cloned();
$embedded->name = 'name';
$owners = [];
foreach ([1, 2] as $id) {
    $owner = new CloneOwner();
    $owner->id = $id;
    $owner->embedded = $embedded;
    $dm->persist($owner);
    $owners[] = $owner;
}
$dm->flush();
$out['embedded_clone'] = [
    'clones' => Cloned::$clones,
    'names' => array_map(static fn (CloneOwner $owner): ?string => $owner->embedded->name, $owners),
    'stored' => $rows(CloneOwner::class),
];

$dm->getClient()->dropDatabase('shadowed_properties');

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
