/**
 Recorded Amazon answer shapes for the direct readers' tests, with every account
 number, identifier and address made up.

 The XML tag names and the JSON fields are those the installed `aws-cli/2.37.9`
 model and the real captures of 2026-12-26 use; the values are made up.

 @module
 */

//region Values

/**
 Made-up account number, marked as fake by its repeated zeroes.
 */
export const MADE_UP_ACCOUNT: string = '000000000000';

/**
 Made-up access key id for tests that sign local requests.
 */
export const MADE_UP_ACCESS_KEY: string = 'made-up-access-key-id';

/**
 Made-up secret key for tests that sign local requests.
 */
export const MADE_UP_SECRET_KEY: string = 'made-up-secret-key';

/**
 Made-up session token for tests that sign local requests.
 */
export const MADE_UP_SESSION_TOKEN: string = 'made-up-session-token';

//endregion Values

//region EC2 answers

/**
 `ec2 describe-regions`: two regions, one geography entry each.
 */
export const REGIONS_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <regionInfo>
    <item>
      <regionName>us-east-1</regionName>
      <regionEndpoint>ec2.us-east-1.amazonaws.com</regionEndpoint>
      <optInStatus>opt-in-not-required</optInStatus>
      <geographySet><item><name>United States</name></item></geographySet>
    </item>
    <item>
      <regionName>eu-west-1</regionName>
      <regionEndpoint>ec2.eu-west-1.amazonaws.com</regionEndpoint>
      <optInStatus>opt-in-not-required</optInStatus>
      <geographySet><item><name>Europe</name></item></geographySet>
    </item>
  </regionInfo>
</DescribeRegionsResponse>`;

/**
 `ec2 describe-regions` with an empty region list.
 */
export const EMPTY_REGIONS_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <regionInfo/>
</DescribeRegionsResponse>`;

/**
 `ec2 describe-instance-types` page one: one type and a next page token.
 */
export const INSTANCE_TYPES_PAGE_ONE_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeInstanceTypesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <instanceTypeSet>
    <item>
      <instanceType>m7i.large</instanceType>
      <currentGeneration>true</currentGeneration>
      <freeTierEligible>false</freeTierEligible>
      <supportedUsageClasses><item>on-demand</item><item>spot</item></supportedUsageClasses>
      <supportedRootDeviceTypes><item>ebs</item></supportedRootDeviceTypes>
      <supportedVirtualizationTypes><item>hvm</item></supportedVirtualizationTypes>
      <bareMetal>false</bareMetal>
      <hypervisor>nitro</hypervisor>
      <burstablePerformanceSupported>false</burstablePerformanceSupported>
      <supportedBootModes/>
      <processorInfo>
        <supportedArchitectures><item>x86_64</item></supportedArchitectures>
        <sustainedClockSpeedInGhz>2.7</sustainedClockSpeedInGhz>
      </processorInfo>
      <vCpuInfo>
        <defaultVCpus>2</defaultVCpus>
        <defaultCores>1</defaultCores>
        <defaultThreadsPerCore>2</defaultThreadsPerCore>
      </vCpuInfo>
      <memoryInfo>
        <sizeInMiB>8192</sizeInMiB>
      </memoryInfo>
    </item>
  </instanceTypeSet>
  <nextToken>page-2</nextToken>
</DescribeInstanceTypesResponse>`;

/**
 `ec2 describe-instance-types` page two: one more type, no token.
 */
export const INSTANCE_TYPES_PAGE_TWO_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeInstanceTypesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <instanceTypeSet>
    <item>
      <instanceType>t4g.nano</instanceType>
      <supportedUsageClasses><item>on-demand</item><item>spot</item></supportedUsageClasses>
      <supportedVirtualizationTypes><item>hvm</item></supportedVirtualizationTypes>
      <burstablePerformanceSupported>true</burstablePerformanceSupported>
      <processorInfo>
        <supportedArchitectures><item>arm64</item></supportedArchitectures>
      </processorInfo>
      <vCpuInfo><defaultVCpus>2</defaultVCpus></vCpuInfo>
      <memoryInfo><sizeInMiB>512</sizeInMiB></memoryInfo>
    </item>
  </instanceTypeSet>
</DescribeInstanceTypesResponse>`;

/**
 `ec2 describe-spot-price-history`: two prices, a timestamp with and without
 fractional digits.
 */
export const SPOT_PRICES_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeSpotPriceHistoryResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <spotPriceHistorySet>
    <item>
      <availabilityZone>us-east-1a</availabilityZone>
      <instanceType>m7i.large</instanceType>
      <productDescription>Linux/UNIX</productDescription>
      <spotPrice>0.042400</spotPrice>
      <timestamp>2026-12-26T12:00:00.000Z</timestamp>
    </item>
    <item>
      <availabilityZone>us-east-1b</availabilityZone>
      <instanceType>m7i.large</instanceType>
      <productDescription>Linux/UNIX</productDescription>
      <spotPrice>0.043100</spotPrice>
      <timestamp>2026-12-26T12:30:00.500Z</timestamp>
    </item>
  </spotPriceHistorySet>
</DescribeSpotPriceHistoryResponse>`;

/**
 `ec2 describe-instances`: one reservation with one tagged running machine.
 */
export const INSTANCES_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <reservationSet>
    <item>
      <reservationId>r-00000000000000001</reservationId>
      <ownerId>${MADE_UP_ACCOUNT}</ownerId>
      <groupSet>
        <item>
          <groupId>sg-00000000000000001</groupId>
          <groupName>mvm-no-inbound</groupName>
        </item>
      </groupSet>
      <instancesSet>
        <item>
          <instanceId>i-00000000000000001</instanceId>
          <imageId>ami-00000000000000001</imageId>
          <instanceState><code>16</code><name>running</name></instanceState>
          <privateDnsName>ip-10-0-0-1.ec2.internal</privateDnsName>
          <dnsName>ec2-203-0-113-1.compute-1.amazonaws.com</dnsName>
          <reason/>
          <keyName>made-up-key</keyName>
          <amiLaunchIndex>0</amiLaunchIndex>
          <productCodes/>
          <instanceType>m7i.large</instanceType>
          <launchTime>2026-12-26T10:00:00.000Z</launchTime>
          <placement>
            <availabilityZone>us-east-1a</availabilityZone>
            <tenancy>default</tenancy>
          </placement>
          <monitoring><state>disabled</state></monitoring>
          <subnetId>subnet-00000000000000001</subnetId>
          <vpcId>vpc-00000000000000001</vpcId>
          <privateIpAddress>10.0.0.1</privateIpAddress>
          <sourceDestCheck>true</sourceDestCheck>
          <groupSet>
            <item>
              <groupId>sg-00000000000000001</groupId>
              <groupName>mvm-no-inbound</groupName>
            </item>
          </groupSet>
          <architecture>x86_64</architecture>
          <rootDeviceType>ebs</rootDeviceType>
          <rootDeviceName>/dev/sda1</rootDeviceName>
          <blockDeviceMapping/>
          <virtualizationType>hvm</virtualizationType>
          <clientToken>made-up-request-token</clientToken>
          <ebsOptimized>false</ebsOptimized>
          <enaSupport>true</enaSupport>
          <cpuOptions>
            <coreCount>1</coreCount>
            <threadsPerCore>2</threadsPerCore>
          </cpuOptions>
          <hypervisor>nitro</hypervisor>
          <networkInterfaceSet/>
          <iamInstanceProfile>
            <arn>arn:aws:iam::${MADE_UP_ACCOUNT}:instance-profile/mvm-machine</arn>
            <id>AIDA00000000000MADEUP</id>
          </iamInstanceProfile>
          <instanceLifecycle>spot</instanceLifecycle>
          <tagSet>
            <item><key>Name</key><value>mvm-dev</value></item>
            <item><key>mvm:narrow</key><value>true</value></item>
          </tagSet>
        </item>
      </instancesSet>
    </item>
  </reservationSet>
</DescribeInstancesResponse>`;

/**
 `ec2 describe-instances` with no reservation.
 */
export const EMPTY_INSTANCES_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <requestId>made-up-request</requestId>
  <reservationSet/>
</DescribeInstancesResponse>`;

/**
 A region answer whose text holds a standard entity.
 */
export const ENTITY_REGIONS_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
  <regionInfo>
    <item>
      <regionName>us-east-1 &amp; eu-west-1 &lt;x&gt;</regionName>
    </item>
  </regionInfo>
</DescribeRegionsResponse>`;

/**
 An answer that declares and uses an entity of its own: it must be refused.
 */
export const EXTERNAL_ENTITY_XML: string = `<?xml version="1.0"?>
<!DOCTYPE foo [<!ENTITY xxe SYSTEM "file:///etc/passwd">]>
<DescribeRegionsResponse>
  <regionInfo><item><regionName>&xxe;</regionName></item></regionInfo>
</DescribeRegionsResponse>`;

/**
 An answer cut off in the middle of its tree.
 */
export const CUT_OFF_REGIONS_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<DescribeRegionsResponse>
  <regionInfo><item>`;

/**
 An EC2 refusal carrying an account number and an ARN, both made up and both
 to be masked.
 */
export const REFUSAL_XML: string = `<?xml version="1.0" encoding="UTF-8"?>
<Response>
  <Errors>
    <Error>
      <Code>InvalidGroup.Duplicate</Code>
      <Message>The group for ${MADE_UP_ACCOUNT} with arn:aws:iam::${MADE_UP_ACCOUNT}:role/made-up already exists</Message>
    </Error>
  </Errors>
  <RequestID>made-up-request</RequestID>
</Response>`;

//endregion EC2 answers

//region JSON answers

/**
 `service-quotas list-service-quotas`: page one with one quota and a token.
 */
export const QUOTAS_PAGE_ONE_JSON: string = JSON.stringify({
  NextToken: 'quota-page-2',
  Quotas: [{
    Adjustable: true,
    GlobalQuota: false,
    QuotaArn: `arn:aws:servicequotas:us-east-1:${MADE_UP_ACCOUNT}:ec2/L-1216C47A`,
    QuotaCode: 'L-1216C47A',
    QuotaName: 'Running On-Demand Standard instances',
    ServiceCode: 'ec2',
    ServiceName: 'Amazon Elastic Compute Cloud (Amazon EC2)',
    Unit: 'None',
    Value: 32,
  },],
},);

/**
 `service-quotas list-service-quotas`: page two with one more quota.
 */
export const QUOTAS_PAGE_TWO_JSON: string = JSON.stringify({
  Quotas: [{
    Adjustable: true,
    GlobalQuota: false,
    QuotaArn: `arn:aws:servicequotas:us-east-1:${MADE_UP_ACCOUNT}:ec2/L-34B43A08`,
    QuotaCode: 'L-34B43A08',
    QuotaName: 'All Standard Spot Instance Requests',
    ServiceCode: 'ec2',
    ServiceName: 'Amazon Elastic Compute Cloud (Amazon EC2)',
    Unit: 'None',
    Value: 64,
  },],
},);

/**
 `service-quotas get-aws-default-service-quota`: one quota object.
 */
export const DEFAULT_QUOTA_JSON: string = JSON.stringify({
  Quota: {
    Adjustable: true,
    Description: 'Maximum number of vCPUs assigned to Standard instances.',
    GlobalQuota: false,
    QuotaArn: `arn:aws:servicequotas:us-east-1:${MADE_UP_ACCOUNT}:ec2/L-1216C47A`,
    QuotaCode: 'L-1216C47A',
    QuotaName: 'Running On-Demand Standard instances',
    ServiceCode: 'ec2',
    ServiceName: 'Amazon Elastic Compute Cloud (Amazon EC2)',
    Unit: 'None',
    Value: 5,
  },
},);

/**
 `pricing get-products`: page one with one product and a token.
 */
export const PRODUCTS_PAGE_ONE_JSON: string = JSON.stringify({
  FormatVersion: 'aws_v1',
  NextToken: 'product-page-2',
  PriceList: [JSON.stringify({ product: { attributes: { instanceType: 'm7i.large', }, }, },),],
},);

/**
 `pricing get-products`: page two with one more product.
 */
export const PRODUCTS_PAGE_TWO_JSON: string = JSON.stringify({
  FormatVersion: 'aws_v1',
  PriceList: [JSON.stringify({ product: { attributes: { instanceType: 'm7i.xlarge', }, }, },),],
},);

/**
 A JSON refusal carrying an account number and an ARN, both made up.
 */
export const REFUSAL_JSON: string = JSON.stringify({
  __type: `com.amazonaws.servicequotas#UnrecognizedClientException`,
  message: `The security token for ${MADE_UP_ACCOUNT} is invalid: arn:aws:iam::${MADE_UP_ACCOUNT}:role/made-up`,
},);

/**
 A JSON refusal that asks for another try later.
 */
export const THROTTLING_JSON: string = JSON.stringify({
  __type: 'com.amazonaws.pricing#ThrottlingException',
  message: 'Rate exceeded',
},);

/**
 A JSON refusal with no `__type`.
 */
export const NAMELESS_REFUSAL_JSON: string = JSON.stringify({
  message: 'The request is malformed',
},);

//endregion JSON answers
